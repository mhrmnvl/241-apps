use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::openapi::build_openapi_document;
use admission_service::platform::account_provisioning::HttpAccountProvisioning;
use admission_service::platform::reference_lookup::HttpReferenceLookup;
use admission_service::platform::region_lookup::HttpRegionLookup;
use admission_service::platform::student_enrollment::HttpStudentEnrollment;
use admission_service::shared::password::PasswordHasher;
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::state::AdmissionState;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use chrono::NaiveDate;
use chrono_tz::Asia::Jakarta;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{HttpS3Storage, ObjectStoragePort, S3StorageConfig};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{bearer_token, method, path, path_regex};
use wiremock::{Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ADMIN_PERMS: [&str; 12] = [
    "admissions.read",
    "admission-documents.read",
    "admission-documents.verify",
    "admission-decisions.read",
    "admission-decisions.decide",
    "admission-enrollments.read",
    "admission-enrollments.nis",
    "admission-enrollments.process",
    "admission-late-documents.read",
    "admission-late-documents.upload",
    "admission-late-documents.verify",
    "admission-payments.verify",
];

struct StubIdentity {
    tokens: HashMap<String, Identity>,
}

impl IdentityPort for StubIdentity {
    fn resolve<'life0, 'life1, 'async_trait>(
        &'life0 self,
        access_token: &'life1 str,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = Result<Option<Identity>, AppError>>
                + Send
                + 'async_trait,
        >,
    >
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        let found = self.tokens.get(access_token).cloned();
        Box::pin(async move { Ok(found) })
    }
}

#[derive(Default)]
struct RecordingAudit {
    entries: Mutex<Vec<AuditLogEntry>>,
}

impl RecordingAudit {
    fn actions(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let guard = self.entries.lock().map_err(|_| "audit lock poisoned")?;
        Ok(guard.iter().map(|e| e.action.clone()).collect())
    }
}

impl AuditLogClient for RecordingAudit {
    fn create<'life0, 'async_trait>(
        &'life0 self,
        entry: AuditLogEntry,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), AppError>> + Send + 'async_trait>,
    >
    where
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            let mut guard = self
                .entries
                .lock()
                .map_err(|_| AppError::internal("audit lock poisoned"))?;
            guard.push(entry);
            Ok(())
        })
    }
}

struct Harness {
    router: Router,
    audit: Arc<RecordingAudit>,
}

fn make_identity(user_id: Uuid, identifier: &str, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        identifier: identifier.to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
    }
}

fn build_tokens() -> HashMap<String, Identity> {
    let mut tokens = HashMap::new();
    tokens.insert(
        "admin-token".to_owned(),
        make_identity(Uuid::new_v4(), "admin@mts241.sch.id", &ADMIN_PERMS),
    );
    tokens.insert(
        "plain-token".to_owned(),
        make_identity(Uuid::new_v4(), "plain@mts241.sch.id", &[]),
    );
    tokens
}

fn make_storage(s3_uri: &str) -> Arc<dyn ObjectStoragePort> {
    Arc::new(HttpS3Storage::new(
        reqwest::Client::new(),
        S3StorageConfig {
            endpoint: s3_uri.to_owned(),
            region: "us-east-1".to_owned(),
            bucket: "admission-test".to_owned(),
            access_key_id: "ak-test".to_owned(),
            secret_access_key: "sk-test".to_owned(),
        },
        Duration::from_secs(2),
    ))
}

fn build_harness(
    pool: PgPool,
    upstream_uri: &str,
    student_uri: Option<&str>,
    s3_uri: Option<&str>,
) -> Harness {
    let audit = Arc::new(RecordingAudit::default());
    let client = ServiceClient::new(
        reqwest::Client::new(),
        "prov-secret".to_owned(),
        Duration::from_secs(2),
    );
    let state = AdmissionState {
        pool,
        tz: Jakarta,
        bulk_request_timeout: Duration::from_secs(60),
        provisioning_token: "prov-secret".to_owned(),
        identity: Arc::new(StubIdentity {
            tokens: build_tokens(),
        }),
        audit_log: Arc::clone(&audit) as Arc<dyn AuditLogClient>,
        storage: make_storage(s3_uri.unwrap_or("http://127.0.0.1:9")),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            reqwest::Client::new(),
            upstream_uri,
            "prov-secret",
            Duration::from_secs(2),
        )),
        reference_lookup: Arc::new(HttpReferenceLookup::new(
            client.clone(),
            upstream_uri,
            upstream_uri,
        )),
        region_lookup: Arc::new(HttpRegionLookup::new(client, upstream_uri)),
        student_enrollment: Arc::new(HttpStudentEnrollment::new(
            reqwest::Client::new(),
            student_uri.map(str::to_owned),
            Duration::from_millis(800),
        )),
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), 20, 0),
    };
    Harness {
        router: build_router(state),
        audit,
    }
}

async fn send_json(
    router: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = if let Some(payload) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&payload)?))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = router.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

async fn send_file_upload(
    router: &Router,
    uri: &str,
    token: &str,
    filename: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----late-doc-boundary";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {mime}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))?;
    let resp = router.clone().oneshot(req).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = if raw.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&raw)?
    };
    Ok((status, parsed))
}

async fn seed_wave(pool: &PgPool, ay_id: Uuid, code: &str) -> Result<Uuid, sqlx::Error> {
    let wave_id = Uuid::new_v4();
    let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
    let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
    sqlx::query(
        "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
         VALUES ($1, $2, $3, $4, $5, $6, 50, 150000)",
    )
    .bind(wave_id)
    .bind(format!("Gelombang {code}"))
    .bind(code)
    .bind(ay_id)
    .bind(start)
    .bind(end)
    .execute(pool)
    .await?;
    Ok(wave_id)
}

async fn seed_app(
    pool: &PgPool,
    wave_id: Uuid,
    reg: &str,
    name: &str,
    status: &str,
    pay_status: &str,
) -> Result<Uuid, sqlx::Error> {
    let app_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_applications \
            (id, user_id, wave_id, registration_number, full_name, status, gender, birth_place, birth_date, nik, submitted_at, verified_at) \
         VALUES ($1, $2, $3, $4, $5, $6, 'MALE', 'Garut', '2014-05-01', $7, NOW(), NOW())",
    )
    .bind(app_id)
    .bind(Uuid::new_v4())
    .bind(wave_id)
    .bind(reg)
    .bind(name)
    .bind(status)
    .bind(format!("3205{:012}", app_id.as_u128() % 1_000_000_000_000))
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, 150000, $2)",
    )
    .bind(app_id)
    .bind(pay_status)
    .execute(pool)
    .await?;
    Ok(app_id)
}

async fn seed_doc(
    pool: &PgPool,
    app_id: Uuid,
    code: &str,
    status: &str,
) -> Result<Uuid, sqlx::Error> {
    let file_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
         VALUES ($1, $2, 'doc.pdf', 'doc.pdf', 'application/pdf', 100, $3)",
    )
    .bind(file_id)
    .bind(app_id)
    .bind(format!("admission/documents/{file_id}.pdf"))
    .execute(pool)
    .await?;
    let type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM admission_document_types WHERE code = $1")
            .bind(code)
            .fetch_one(pool)
            .await?;
    let doc_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_documents (id, application_id, document_type_id, file_id, status) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(doc_id)
    .bind(app_id)
    .bind(type_id)
    .bind(file_id)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(doc_id)
}

#[derive(Clone)]
struct NisPatchRecorder {
    calls: Arc<Mutex<Vec<(String, String)>>>,
    fail_on_nis: Arc<Mutex<Option<String>>>,
}

impl Respond for NisPatchRecorder {
    fn respond(&self, request: &WireRequest) -> ResponseTemplate {
        let path_str = request.url.path().to_owned();
        let body: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
        let nis = body["nis"].as_str().unwrap_or_default().to_owned();
        if let Ok(mut guard) = self.calls.lock() {
            guard.push((path_str, nis.clone()));
        }
        let should_fail = self
            .fail_on_nis
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .is_some_and(|target| target == nis);
        if should_fail {
            ResponseTemplate::new(409).set_body_json(json!({ "message": "Duplicate NIS" }))
        } else {
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "ok": true } }))
        }
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn all_19_routes_reject_missing_permission_with_403(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let h = build_harness(pool, &upstream.uri(), None, None);
    let id = Uuid::new_v4();
    let routes: [(Method, String, Option<Value>); 19] = [
        (Method::GET, "/admissions/document-reviews".to_owned(), None),
        (
            Method::GET,
            format!("/admissions/document-reviews/{id}"),
            None,
        ),
        (
            Method::PATCH,
            format!("/admissions/document-reviews/{id}/documents/{id}"),
            Some(json!({ "status": "APPROVED" })),
        ),
        (
            Method::POST,
            format!("/admissions/document-reviews/{id}/send"),
            Some(json!({})),
        ),
        (Method::GET, "/admissions/decisions".to_owned(), None),
        (
            Method::POST,
            "/admissions/decisions/accept-many".to_owned(),
            Some(json!({ "applicationIds": [id] })),
        ),
        (
            Method::POST,
            format!("/admissions/decisions/{id}/accept"),
            Some(json!({})),
        ),
        (
            Method::POST,
            format!("/admissions/decisions/{id}/reject"),
            Some(json!({ "reason": "alasan" })),
        ),
        (
            Method::POST,
            format!("/admissions/decisions/{id}/cancel-acceptance"),
            Some(json!({ "reason": "alasan" })),
        ),
        (
            Method::POST,
            format!("/admissions/decisions/{id}/cancel-rejection"),
            Some(json!({ "reason": "alasan" })),
        ),
        (Method::GET, "/admissions/enrollments".to_owned(), None),
        (
            Method::GET,
            format!("/admissions/enrollments/nis-preview?academicYearId={id}"),
            None,
        ),
        (
            Method::POST,
            "/admissions/enrollments/nis".to_owned(),
            Some(json!({ "academicYearId": id, "expectedChanges": 0 })),
        ),
        (
            Method::POST,
            "/admissions/enrollments/nis-lock".to_owned(),
            Some(json!({ "academicYearId": id })),
        ),
        (
            Method::POST,
            "/admissions/enrollments/process".to_owned(),
            Some(json!({ "applicationIds": [id] })),
        ),
        (
            Method::PATCH,
            format!("/admissions/enrollments/{id}/placement"),
            Some(json!({ "admissionType": "NEW", "targetGradeId": id })),
        ),
        (Method::GET, "/admissions/late-documents".to_owned(), None),
        (
            Method::PATCH,
            format!("/admissions/late-documents/{id}/documents/{id}"),
            Some(json!({ "status": "APPROVED" })),
        ),
        (
            Method::POST,
            format!("/admissions/late-documents/{id}/documents/{id}"),
            None,
        ),
    ];
    for (m, uri, payload) in routes {
        let status = if m == Method::POST && uri.contains("/late-documents/") {
            send_file_upload(
                &h.router,
                &uri,
                "plain-token",
                "a.pdf",
                "application/pdf",
                b"%PDF-1.7",
            )
            .await?
            .0
        } else {
            send_json(&h.router, m, &uri, Some("plain-token"), payload)
                .await?
                .0
        };
        assert_eq!(status, StatusCode::FORBIDDEN, "expected 403 for {uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn document_reviews_flow_covers_queue_detail_decide_send_and_verify(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    let wave_id = seed_wave(&pool, ay_id, "REV1").await?;
    let app_id = seed_app(&pool, wave_id, "REV1-0001", "Alya", "SUBMITTED", "VERIFIED").await?;
    let kk_id = seed_doc(&pool, app_id, "FAMILY_CARD", "PENDING").await?;
    let akta_id = seed_doc(&pool, app_id, "BIRTH_CERTIFICATE", "PENDING").await?;
    let photo_id = seed_doc(&pool, app_id, "PHOTO", "PENDING").await?;
    let h = build_harness(pool.clone(), &upstream.uri(), None, None);

    let (s_q, q) = send_json(
        &h.router,
        Method::GET,
        "/admissions/document-reviews?tab=waiting",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_q, StatusCode::OK);
    assert_eq!(q["meta"]["counts"]["waiting"], 1);
    assert_eq!(q["data"][0]["applicationId"], app_id.to_string());

    let (s_d, detail) = send_json(
        &h.router,
        Method::GET,
        &format!("/admissions/document-reviews/{app_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_d, StatusCode::OK);
    assert_eq!(detail["data"]["readOnly"], false);

    let (s_blk, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/document-reviews/{app_id}/send"),
        Some("admin-token"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(s_blk, StatusCode::CONFLICT);

    for doc_id in [kk_id, akta_id, photo_id] {
        let (s_dec, _) = send_json(
            &h.router,
            Method::PATCH,
            &format!("/admissions/document-reviews/{app_id}/documents/{doc_id}"),
            Some("admin-token"),
            Some(json!({ "status": "APPROVED" })),
        )
        .await?;
        assert_eq!(s_dec, StatusCode::OK);
    }

    let (s_send, send_body) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/document-reviews/{app_id}/send"),
        Some("admin-token"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(s_send, StatusCode::CREATED);
    assert_eq!(send_body["data"]["status"], "VERIFIED");
    assert_eq!(send_body["data"]["outcome"], "APPROVED");
    assert_eq!(send_body["data"]["verified"], true);
    assert!(
        h.audit
            .actions()?
            .iter()
            .any(|a| a.contains("document_review"))
    );
    Ok(())
}

async fn mount_academic_year(upstream: &MockServer, ay_id: Uuid) {
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "id": ay_id, "name": "2026/2027" }] })),
        )
        .mount(upstream)
        .await;
}

#[sqlx::test(migrations = "./migrations")]
async fn decisions_flow_covers_queue_accept_many_reject_and_cancellations(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    mount_academic_year(&upstream, ay_id).await;
    let wave_id = seed_wave(&pool, ay_id, "DEC1").await?;
    let a1 = seed_app(&pool, wave_id, "DEC1-0001", "Satu", "VERIFIED", "VERIFIED").await?;
    let a2 = seed_app(&pool, wave_id, "DEC1-0002", "Dua", "VERIFIED", "VERIFIED").await?;
    for code in ["FAMILY_CARD", "BIRTH_CERTIFICATE", "PHOTO"] {
        seed_doc(&pool, a2, code, "APPROVED").await?;
    }
    let a3 = seed_app(&pool, wave_id, "DEC1-0003", "Tiga", "SUBMITTED", "PENDING").await?;
    let h = build_harness(pool.clone(), &upstream.uri(), None, None);

    let (s_bad, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/decisions/accept-many",
        Some("admin-token"),
        Some(json!({ "applicationIds": [] })),
    )
    .await?;
    assert_eq!(s_bad, StatusCode::BAD_REQUEST);

    let too_many: Vec<Uuid> = (0..51).map(|_| Uuid::new_v4()).collect();
    let (s_51, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/decisions/accept-many",
        Some("admin-token"),
        Some(json!({ "applicationIds": too_many })),
    )
    .await?;
    assert_eq!(s_51, StatusCode::BAD_REQUEST);

    let (s_many, many) = send_json(
        &h.router,
        Method::POST,
        "/admissions/decisions/accept-many",
        Some("admin-token"),
        Some(json!({ "applicationIds": [a1, a3, a1], "note": "Lulus" })),
    )
    .await?;
    assert_eq!(s_many, StatusCode::CREATED);
    assert_eq!(many["data"]["results"][0]["outcome"], "ACCEPTED");
    assert_eq!(many["data"]["results"][1]["outcome"], "SKIPPED");

    let (s_ca, ca) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/decisions/{a1}/cancel-acceptance"),
        Some("admin-token"),
        Some(json!({ "reason": "Tinjau ulang" })),
    )
    .await?;
    assert_eq!(s_ca, StatusCode::CREATED);
    assert_eq!(ca["data"]["status"], "VERIFIED");

    let (s_acc, acc) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/decisions/{a1}/accept"),
        Some("admin-token"),
        Some(json!({ "note": "Diterima" })),
    )
    .await?;
    assert_eq!(s_acc, StatusCode::CREATED);
    assert_eq!(acc["data"]["applicationId"], a1.to_string());
    assert_eq!(acc["data"]["status"], "ACCEPTED");

    let (s_rej_sub, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/decisions/{a3}/reject"),
        Some("admin-token"),
        Some(json!({ "reason": "Belum verifikasi" })),
    )
    .await?;
    assert_eq!(s_rej_sub, StatusCode::CONFLICT);

    let (s_rej, rej) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/decisions/{a2}/reject"),
        Some("admin-token"),
        Some(json!({ "reason": "Kuota habis" })),
    )
    .await?;
    assert_eq!(s_rej, StatusCode::CREATED);
    assert_eq!(rej["data"]["status"], "REJECTED");

    let (s_cr, cr) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/decisions/{a2}/cancel-rejection"),
        Some("admin-token"),
        Some(json!({ "reason": "Banding" })),
    )
    .await?;
    assert_eq!(s_cr, StatusCode::CREATED);
    assert_eq!(cr["data"]["status"], "VERIFIED");
    assert_eq!(cr["data"]["verified"], true);

    let (s_q, q) = send_json(
        &h.router,
        Method::GET,
        "/admissions/decisions?tab=accepted",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_q, StatusCode::OK);
    assert_eq!(q["meta"]["counts"]["accepted"], 1);
    assert_eq!(q["meta"]["counts"]["waiting"], 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enrollments_nis_two_pass_sync_recovery_and_lock_work(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let student_srv = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    mount_academic_year(&upstream, ay_id).await;
    let g7 = Uuid::new_v4();
    let g8 = Uuid::new_v4();
    let wave_id = seed_wave(&pool, ay_id, "NIS1").await?;
    let s_a = Uuid::new_v4();
    let s_b = Uuid::new_v4();
    let app_a = seed_app(&pool, wave_id, "NIS1-0001", "Ahmad", "ENROLLED", "VERIFIED").await?;
    let app_b = seed_app(&pool, wave_id, "NIS1-0002", "Budi", "ENROLLED", "VERIFIED").await?;
    let app_held = seed_app(
        &pool,
        wave_id,
        "NIS1-0003",
        "Citra",
        "ENROLLING",
        "VERIFIED",
    )
    .await?;
    sqlx::query(
        "UPDATE admission_applications SET target_grade_id = $2, target_grade_level = 7, nis = '262707002', enrolled_student_id = $3 WHERE id = $1",
    )
    .bind(app_a)
    .bind(g7)
    .bind(s_a)
    .execute(&pool)
    .await?;
    sqlx::query(
        "UPDATE admission_applications SET target_grade_id = $2, target_grade_level = 7, nis = '262707001', enrolled_student_id = $3 WHERE id = $1",
    )
    .bind(app_b)
    .bind(g7)
    .bind(s_b)
    .execute(&pool)
    .await?;
    sqlx::query(
        "UPDATE admission_applications SET target_grade_id = $2, target_grade_level = 7, nis = '262707009' WHERE id = $1",
    )
    .bind(app_held)
    .bind(g7)
    .execute(&pool)
    .await?;

    Mock::given(method("GET"))
        .and(path("/grades/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": g7, "level": 7, "name": "7" }, { "id": g8, "level": 8, "name": "8" }]
        })))
        .mount(&upstream)
        .await;

    let calls = Arc::new(Mutex::new(Vec::new()));
    let fail_on_nis = Arc::new(Mutex::new(Some("262707001".to_owned())));
    Mock::given(method("PATCH"))
        .and(path_regex("^/students/"))
        .and(bearer_token("admin-token"))
        .respond_with(NisPatchRecorder {
            calls: Arc::clone(&calls),
            fail_on_nis: Arc::clone(&fail_on_nis),
        })
        .mount(&student_srv)
        .await;

    let h = build_harness(
        pool.clone(),
        &upstream.uri(),
        Some(&student_srv.uri()),
        None,
    );
    let (s_eq, eq) = send_json(
        &h.router,
        Method::GET,
        "/admissions/enrollments?tab=held",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_eq, StatusCode::OK);
    assert_eq!(eq["meta"]["counts"]["held"], 1);
    assert_eq!(eq["meta"]["counts"]["done"], 2);

    let (s_prev, prev) = send_json(
        &h.router,
        Method::GET,
        &format!("/admissions/enrollments/nis-preview?academicYearId={ay_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_prev, StatusCode::OK);
    assert_eq!(prev["data"]["changes"], 3);

    let (s_mismatch, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/enrollments/nis",
        Some("admin-token"),
        Some(json!({ "academicYearId": ay_id, "expectedChanges": 0 })),
    )
    .await?;
    assert_eq!(s_mismatch, StatusCode::CONFLICT);

    let (s_held_err, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/enrollments/nis",
        Some("admin-token"),
        Some(json!({ "academicYearId": ay_id, "expectedChanges": 3 })),
    )
    .await?;
    assert_eq!(s_held_err, StatusCode::CONFLICT);

    sqlx::query("UPDATE admission_applications SET status = 'ACCEPTED', nis = NULL WHERE id = $1")
        .bind(app_held)
        .execute(&pool)
        .await?;

    let (s_comp, comp) = send_json(
        &h.router,
        Method::POST,
        "/admissions/enrollments/nis",
        Some("admin-token"),
        Some(json!({ "academicYearId": ay_id, "expectedChanges": 2 })),
    )
    .await?;
    assert_eq!(s_comp, StatusCode::CREATED);
    assert_eq!(comp["data"]["failed"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        comp["data"]["failed"][0]["applicationId"],
        app_a.to_string()
    );
    {
        let recorded = calls.lock().map_err(|_| "lock")?;
        assert_eq!(recorded.len(), 4);
        assert!(
            recorded[..2]
                .iter()
                .all(|(_, nis)| nis.starts_with('T') && nis.len() == 19),
            "expected Pass 1 T{{hex18}} parking before Pass 2: {:?}",
            *recorded
        );
        assert!(recorded[2..].iter().any(|(_, nis)| nis == "262707001"));
        assert!(recorded[2..].iter().any(|(_, nis)| nis == "262707002"));
    }

    {
        let mut g = fail_on_nis.lock().map_err(|_| "lock")?;
        *g = None;
    }
    let (s_rec, rec) = send_json(
        &h.router,
        Method::POST,
        "/admissions/enrollments/nis",
        Some("admin-token"),
        Some(json!({ "academicYearId": ay_id, "expectedChanges": 0, "syncStudents": true })),
    )
    .await?;
    assert_eq!(s_rec, StatusCode::CREATED);
    assert_eq!(rec["data"]["failed"].as_array().map(Vec::len), Some(0));

    let (s_pl, pl) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/enrollments/{app_held}/placement"),
        Some("admin-token"),
        Some(json!({ "admissionType": "TRANSFER", "targetGradeId": g8 })),
    )
    .await?;
    assert_eq!(s_pl, StatusCode::OK);
    assert_eq!(pl["data"]["targetGradeLevel"], 8);

    let (s_lock, lock) = send_json(
        &h.router,
        Method::POST,
        "/admissions/enrollments/nis-lock",
        Some("admin-token"),
        Some(json!({ "academicYearId": ay_id })),
    )
    .await?;
    assert_eq!(s_lock, StatusCode::CREATED);
    assert_eq!(lock["data"]["academicYearId"], ay_id.to_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enrollments_process_persists_inline_nisn_and_handles_partial_success_and_limits(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let student_srv = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    mount_academic_year(&upstream, ay_id).await;
    let g7 = Uuid::new_v4();
    let wave_id = seed_wave(&pool, ay_id, "PRC1").await?;
    let a_ok = seed_app(
        &pool,
        wave_id,
        "PRC1-0001",
        "Santri Ok",
        "ACCEPTED",
        "VERIFIED",
    )
    .await?;
    let a_skip = seed_app(
        &pool,
        wave_id,
        "PRC1-0002",
        "Santri Skip",
        "ACCEPTED",
        "VERIFIED",
    )
    .await?;
    let a_fail = seed_app(
        &pool,
        wave_id,
        "PRC1-0003",
        "Santri Fail",
        "ACCEPTED",
        "VERIFIED",
    )
    .await?;

    sqlx::query(
        "UPDATE admission_applications SET target_grade_id = $2, target_grade_level = 7, nis = '262707001' WHERE id = $1",
    )
    .bind(a_ok)
    .bind(g7)
    .execute(&pool)
    .await?;
    sqlx::query(
        "UPDATE admission_applications SET target_grade_id = $2, target_grade_level = 7, nis = '262707003', nisn = '0099998888' WHERE id = $1",
    )
    .bind(a_fail)
    .bind(g7)
    .execute(&pool)
    .await?;

    let st_ok = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/students/enroll"))
        .respond_with(move |req: &WireRequest| {
            let v: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            if v["nis"] == "262707003" {
                ResponseTemplate::new(409).set_body_json(json!({ "message": "Duplicate NISN" }))
            } else {
                ResponseTemplate::new(201).set_body_json(json!({
                    "data": {
                        "studentId": st_ok,
                        "parentsLinked": 0,
                        "enrollmentCreated": true,
                        "alreadyEnrolled": false
                    }
                }))
            }
        })
        .mount(&student_srv)
        .await;

    let h = build_harness(
        pool.clone(),
        &upstream.uri(),
        Some(&student_srv.uri()),
        None,
    );
    let too_many: Vec<Uuid> = (0..51).map(|_| Uuid::new_v4()).collect();
    let (s_51, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/enrollments/process",
        Some("admin-token"),
        Some(json!({ "applicationIds": too_many })),
    )
    .await?;
    assert_eq!(s_51, StatusCode::BAD_REQUEST);

    let (s_proc, proc_body) = send_json(
        &h.router,
        Method::POST,
        "/admissions/enrollments/process",
        Some("admin-token"),
        Some(json!({
            "applicationIds": [a_ok, a_skip, a_fail],
            "nisn": [{ "applicationId": a_ok, "nisn": "0091234567" }]
        })),
    )
    .await?;
    assert_eq!(s_proc, StatusCode::CREATED);
    assert_eq!(proc_body["data"]["results"][0]["outcome"], "ENROLLED");
    assert_eq!(proc_body["data"]["results"][1]["outcome"], "SKIPPED");
    assert_eq!(proc_body["data"]["results"][2]["outcome"], "FAILED");

    let saved_nisn: Option<String> =
        sqlx::query_scalar("SELECT nisn FROM admission_applications WHERE id = $1")
            .bind(a_ok)
            .fetch_one(&pool)
            .await?;
    assert_eq!(saved_nisn.as_deref(), Some("0091234567"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn late_documents_handles_dates_missing_upload_and_decide(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let s3 = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path_regex("^/admission-test/"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&s3)
        .await;

    let ay_id = Uuid::new_v4();
    let wave_id = seed_wave(&pool, ay_id, "LATE1").await?;
    let app_id = seed_app(&pool, wave_id, "LATE1-0001", "Zaki", "ENROLLED", "VERIFIED").await?;
    let dt_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_document_types (id, code, name, is_required, requirement, late_due_months, sort_order) \
         VALUES ($1, 'LATER_IJAZAH', 'Ijazah SD', false, 'LATER', 2, 18)",
    )
    .bind(dt_id)
    .execute(&pool)
    .await?;

    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{ay_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "sequence": 1, "academicYearName": "2026/2027", "startDate": null, "endDate": null }]
        })))
        .mount(&upstream)
        .await;

    let h = build_harness(pool.clone(), &upstream.uri(), None, Some(&s3.uri()));
    let (s_list, list) = send_json(
        &h.router,
        Method::GET,
        "/admissions/late-documents?state=OPEN",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_list, StatusCode::OK);
    assert_eq!(list["meta"]["datesMissing"], json!(["start", "end"]));
    assert_eq!(list["meta"]["counts"]["onTime"], 1);
    assert_eq!(list["data"][0]["state"], "MISSING");

    let (s_up, up) = send_file_upload(
        &h.router,
        &format!("/admissions/late-documents/{app_id}/documents/{dt_id}"),
        "admin-token",
        "ijazah.pdf",
        "application/pdf",
        b"%PDF-1.7\nbody",
    )
    .await?;
    assert_eq!(s_up, StatusCode::CREATED);
    let doc_id = up["data"]["id"].as_str().ok_or("missing doc id")?;

    let (s_dec, dec) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/late-documents/{app_id}/documents/{doc_id}"),
        Some("admin-token"),
        Some(json!({ "status": "APPROVED" })),
    )
    .await?;
    assert_eq!(s_dec, StatusCode::OK);
    assert_eq!(dec["data"]["status"], "APPROVED");

    let (s_reup, _) = send_file_upload(
        &h.router,
        &format!("/admissions/late-documents/{app_id}/documents/{dt_id}"),
        "admin-token",
        "ijazah2.pdf",
        "application/pdf",
        b"%PDF-1.7\nbody2",
    )
    .await?;
    assert_eq!(s_reup, StatusCode::CONFLICT);
    assert!(
        h.audit
            .actions()?
            .iter()
            .any(|a| a.contains("late_document"))
    );
    Ok(())
}

const EXPECTED_WORKFLOW_QUEUE_PATHS: [(&str, &str); 19] = [
    ("/admissions/document-reviews", "get"),
    ("/admissions/document-reviews/{applicationId}", "get"),
    (
        "/admissions/document-reviews/{applicationId}/documents/{documentId}",
        "patch",
    ),
    ("/admissions/document-reviews/{applicationId}/send", "post"),
    ("/admissions/decisions", "get"),
    ("/admissions/decisions/accept-many", "post"),
    ("/admissions/decisions/{applicationId}/accept", "post"),
    ("/admissions/decisions/{applicationId}/reject", "post"),
    (
        "/admissions/decisions/{applicationId}/cancel-acceptance",
        "post",
    ),
    (
        "/admissions/decisions/{applicationId}/cancel-rejection",
        "post",
    ),
    ("/admissions/enrollments", "get"),
    ("/admissions/enrollments/nis-preview", "get"),
    ("/admissions/enrollments/nis", "post"),
    ("/admissions/enrollments/nis-lock", "post"),
    ("/admissions/enrollments/process", "post"),
    ("/admissions/enrollments/{applicationId}/placement", "patch"),
    ("/admissions/late-documents", "get"),
    (
        "/admissions/late-documents/{applicationId}/documents/{documentTypeId}",
        "post",
    ),
    (
        "/admissions/late-documents/{applicationId}/documents/{documentId}",
        "patch",
    ),
];

#[test]
fn openapi_registers_all_19_workflow_queue_paths() -> TestResult {
    let doc = build_openapi_document();
    for (p, m) in EXPECTED_WORKFLOW_QUEUE_PATHS {
        let item = doc
            .paths
            .paths
            .get(p)
            .ok_or_else(|| format!("missing path {p}"))?;
        let has_op = match m {
            "get" => item.get.is_some(),
            "post" => item.post.is_some(),
            "patch" => item.patch.is_some(),
            _ => false,
        };
        assert!(has_op, "missing {m} on {p}");
    }
    Ok(())
}
