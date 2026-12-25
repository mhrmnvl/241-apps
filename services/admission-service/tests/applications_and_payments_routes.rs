use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::openapi::build_openapi_document;
use admission_service::platform::account_provisioning::{
    AccountProvisioningPort, HttpAccountProvisioning,
};
use admission_service::platform::reference_lookup::{HttpReferenceLookup, ReferenceLookupPort};
use admission_service::platform::region_lookup::{HttpRegionLookup, RegionLookupPort};
use admission_service::platform::student_enrollment::{
    HttpStudentEnrollment, StudentEnrollmentPort,
};
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::shared::time::admission_today;
use admission_service::state::AdmissionState;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::password::PasswordHasher;
use platform_core::service_client::ServiceClient;
use platform_core::storage::{HttpS3Storage, ObjectStoragePort, S3StorageConfig};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{bearer_token, method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ADMIN_PERMS: [&str; 8] = [
    "admissions.read",
    "admissions.create",
    "admission-documents.verify",
    "admission-payments.read",
    "admission-payments.create",
    "admission-payments.verify",
    "admission-decisions.decide",
    "admission-enrollments.process",
];

fn staff_name(user_id: Uuid) -> String {
    format!("Staff {user_id}")
}

struct StubIdentity {
    tokens: HashMap<String, Identity>,
}

#[async_trait]
impl IdentityPort for StubIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(self.tokens.get(access_token).cloned())
    }

    async fn names(&self, user_ids: &[Uuid]) -> HashMap<Uuid, String> {
        user_ids.iter().map(|id| (*id, staff_name(*id))).collect()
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
    admin_id: Uuid,
}

fn make_identity(user_id: Uuid, username: &str, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: username.to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
    }
}

fn build_tokens(admin_id: Uuid) -> HashMap<String, Identity> {
    let mut tokens = HashMap::new();
    tokens.insert(
        "admin-token".to_owned(),
        make_identity(admin_id, "admin@mts241.sch.id", &ADMIN_PERMS),
    );
    tokens.insert(
        "read-only-token".to_owned(),
        make_identity(Uuid::new_v4(), "reader@mts241.sch.id", &["admissions.read"]),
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
    let admin_id = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let client = ServiceClient::new(
        reqwest::Client::new(),
        "prov-secret".to_owned(),
        Duration::from_secs(2),
    );
    let account_provisioning: Arc<dyn AccountProvisioningPort> =
        Arc::new(HttpAccountProvisioning::new(
            reqwest::Client::new(),
            upstream_uri,
            "prov-secret",
            Duration::from_secs(2),
        ));
    let reference_lookup: Arc<dyn ReferenceLookupPort> = Arc::new(HttpReferenceLookup::new(
        client.clone(),
        upstream_uri,
        upstream_uri,
    ));
    let region_lookup: Arc<dyn RegionLookupPort> =
        Arc::new(HttpRegionLookup::new(client, upstream_uri));
    let student_enrollment: Arc<dyn StudentEnrollmentPort> = Arc::new(HttpStudentEnrollment::new(
        reqwest::Client::new(),
        student_uri.map(str::to_owned),
        Duration::from_millis(600),
    ));
    let state = AdmissionState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        provisioning_token: "prov-secret".to_owned(),
        identity: Arc::new(StubIdentity {
            tokens: build_tokens(admin_id),
        }),
        audit_log: Arc::clone(&audit) as Arc<dyn AuditLogClient>,
        storage: make_storage(s3_uri.unwrap_or("http://127.0.0.1:9")),
        account_provisioning,
        reference_lookup,
        region_lookup,
        student_enrollment,
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), 20, 0),
    };
    Harness {
        router: build_router(state),
        audit,
        admin_id,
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

fn multipart_payload(
    boundary: &str,
    fields: &[(&str, &str)],
    file: Option<(&str, &str, &[u8])>,
) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, val) in fields {
        out.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{val}\r\n"
            )
            .as_bytes(),
        );
    }
    if let Some((filename, content_type, bytes)) = file {
        out.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
            )
            .as_bytes(),
        );
        out.extend_from_slice(bytes);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    out
}

async fn send_multipart(
    router: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    fields: &[(&str, &str)],
    file: Option<(&str, &str, &[u8])>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----admission-task6-boundary";
    let body = multipart_payload(boundary, fields, file);
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .header(header::CONTENT_LENGTH, body.len());
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = builder.body(Body::from(body))?;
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

fn valid_pdf() -> Vec<u8> {
    b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n".to_vec()
}

async fn seed_wave(
    pool: &PgPool,
    ay_id: Uuid,
    code: &str,
    offset_days: i64,
    quota: i32,
    fee: i64,
) -> Result<Uuid, sqlx::Error> {
    let wave_id = Uuid::new_v4();
    let today = admission_today(&jakarta_tz());
    let start = today.saturating_add(jiff::Span::new().days(offset_days));
    let end = start.saturating_add(jiff::Span::new().days(30));
    sqlx::query(
        "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, true)",
    )
    .bind(wave_id)
    .bind(format!("Gelombang {code}"))
    .bind(code)
    .bind(ay_id)
    .bind(jiff_sqlx::Date::from(start))
    .bind(jiff_sqlx::Date::from(end))
    .bind(quota)
    .bind(fee)
    .execute(pool)
    .await?;
    Ok(wave_id)
}

async fn seed_bank_account(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    let bank_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_bank_accounts (id, bank_name, account_number, account_holder, is_active) \
         VALUES ($1, 'BSI', '7001122334', 'MTs 241', true)",
    )
    .bind(bank_id)
    .execute(pool)
    .await?;
    Ok(bank_id)
}

async fn seed_app_with_payment(
    pool: &PgPool,
    wave_id: Uuid,
    reg_no: &str,
    name: &str,
    app_status: &str,
    pay_status: &str,
    with_proof: bool,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let app_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(wave_id)
    .bind(reg_no)
    .bind(name)
    .bind(app_status)
    .execute(pool)
    .await?;

    let proof_id = if with_proof {
        let fid = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO files (id, uploaded_by_id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
             VALUES ($1, $2, $3, 'bukti.pdf', 'bukti.pdf', 'application/pdf', 120, 'admission/payments/bukti.pdf')",
        )
        .bind(fid)
        .bind(user_id)
        .bind(app_id)
        .execute(pool)
        .await?;
        Some(fid)
    } else {
        None
    };

    sqlx::query(
        "INSERT INTO admission_payments (application_id, amount, status, proof_file_id) \
         VALUES ($1, 100000, $2, $3)",
    )
    .bind(app_id)
    .bind(pay_status)
    .bind(proof_id)
    .execute(pool)
    .await?;
    Ok((app_id, user_id))
}

async fn mount_s3_put_ok(s3: &MockServer) {
    Mock::given(method("PUT"))
        .and(path_regex("^/admission-test/.*"))
        .respond_with(ResponseTemplate::new(200))
        .mount(s3)
        .await;
}

async fn mount_enroll_upstream_mocks(
    upstream: &MockServer,
    ay_id: Uuid,
    occ_id: Uuid,
    edu_id: Uuid,
) {
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(upstream)
        .await;
    Mock::given(method("POST"))
        .and(path("/occupations/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": occ_id, "name": "Petani", "isActive": true }]
        })))
        .mount(upstream)
        .await;
    Mock::given(method("POST"))
        .and(path("/educations/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": edu_id, "name": "S1", "isActive": true }]
        })))
        .mount(upstream)
        .await;
    Mock::given(method("GET"))
        .and(path_regex("^/accounts/.*"))
        .respond_with(ResponseTemplate::new(404))
        .mount(upstream)
        .await;
    Mock::given(method("POST"))
        .and(path("/religions/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(upstream)
        .await;
}

async fn seed_accepted_for_enroll(
    pool: &PgPool,
    wave_id: Uuid,
    reg_no: &str,
    nis: &str,
    occ_id: Uuid,
    edu_id: Uuid,
    postal_code: Option<&str>,
) -> Result<(Uuid, Uuid, Uuid), Box<dyn std::error::Error>> {
    let app_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let bdate = jiff::civil::date(2013, 5, 10);
    let pdate = jiff::civil::date(1985, 3, 2);
    let income_id = Uuid::parse_str("861993f5-7504-46e8-b888-359c65a4fc6f")?;
    sqlx::query(
        "INSERT INTO admission_applications \
            (id, user_id, wave_id, registration_number, full_name, status, target_grade_id, \
             target_grade_level, nis, nisn, gender, birth_place, birth_date, nik, email, phone, \
             street, rt, rw, village, district, city, province, postal_code) \
         VALUES ($1,$2,$3,$4,'Ahmad Fauzi','ACCEPTED',$5,7,$6,'0131234567','MALE',\
                 'Garut',$7,'3204011005130001','ahmad@example.com','081234567890',\
                 'Jl. Merdeka','01','02','Sukamaju','Tarogong','Garut','Jawa Barat',$8)",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(wave_id)
    .bind(reg_no)
    .bind(grade_id)
    .bind(nis)
    .bind(jiff_sqlx::Date::from(bdate))
    .bind(postal_code)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_application_parents \
            (application_id, relation, name, nik, birth_place, birth_date, phone, \
             occupation_id, education_id, income_range_id, is_primary) \
         VALUES ($1,'FATHER','Budi Fauzi','3204010203850002','Bandung',$2,'081299998888',$3,$4,$5,true)",
    )
    .bind(app_id)
    .bind(jiff_sqlx::Date::from(pdate))
    .bind(occ_id)
    .bind(edu_id)
    .bind(income_id)
    .execute(pool)
    .await?;
    Ok((app_id, user_id, grade_id))
}

async fn seed_verified_docs_and_payment(pool: &PgPool, app_id: Uuid) -> Result<(), sqlx::Error> {
    let fid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
         VALUES ($1,$2,'d.pdf','d.pdf','application/pdf',10,'admission/documents/d.pdf')",
    )
    .bind(fid)
    .bind(app_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_documents (application_id, document_type_id, file_id, status) \
         SELECT $1, id, $2, 'APPROVED' FROM admission_document_types \
         WHERE requirement = 'REQUIRED' AND is_active = true",
    )
    .bind(app_id)
    .bind(fid)
    .execute(pool)
    .await?;
    Ok(())
}

async fn assert_queue_and_eligible(h: &Harness, app_pending: Uuid, app_unpaid: Uuid) -> TestResult {
    let (s_forb, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/payments",
        Some("read-only-token"),
        None,
    )
    .await?;
    assert_eq!(s_forb, StatusCode::FORBIDDEN);

    let (s_q, q_json) = send_json(
        &h.router,
        Method::GET,
        "/admissions/payments?status=PENDING",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_q, StatusCode::OK);
    assert_eq!(q_json["meta"]["counts"]["pending"], 1);
    assert_eq!(q_json["meta"]["counts"]["rejected"], 1);
    assert_eq!(q_json["data"][0]["applicationId"], app_pending.to_string());
    assert_eq!(q_json["data"][0]["amount"], 100_000);
    assert_eq!(q_json["data"][0]["proofUploadedByStaff"], false);

    let (s_el, el_json) = send_json(
        &h.router,
        Method::GET,
        "/admissions/payments/eligible-applications?search=Budi",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_el, StatusCode::OK);
    assert_eq!(el_json["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(el_json["data"][0]["applicationId"], app_unpaid.to_string());
    Ok(())
}

async fn assert_queue_eligible_add(
    h: &Harness,
    bank_id: Uuid,
    app_pending: Uuid,
    app_unpaid: Uuid,
) -> TestResult {
    assert_queue_and_eligible(h, app_pending, app_unpaid).await?;
    let today = admission_today(&jakarta_tz()).to_string();
    let (s_add, add_json) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/payments",
        Some("admin-token"),
        &[
            ("applicationId", &app_unpaid.to_string()),
            ("bankAccountId", &bank_id.to_string()),
            ("bankName", "BSI"),
            ("senderAccountName", "Wali Budi"),
            ("transferDate", &today),
        ],
        Some(("bukti.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_add, StatusCode::CREATED);
    assert_eq!(add_json["data"]["status"], "VERIFIED");
    Ok(())
}

async fn assert_rollover_notifications(
    pool: &PgPool,
    w2: Uuid,
    app_pending: Uuid,
    app_rej_pay: Uuid,
) -> TestResult {
    let (moved_wave_p, moved_amt_p): (Uuid, i64) = sqlx::query_as(
        "SELECT a.wave_id, p.amount FROM admission_applications a JOIN admission_payments p ON p.application_id = a.id WHERE a.id = $1",
    )
    .bind(app_pending)
    .fetch_one(pool)
    .await?;
    assert_eq!(moved_wave_p, w2);
    assert_eq!(moved_amt_p, 250_000);
    let (ntype, ntitle, nmsg): (String, String, String) = sqlx::query_as(
        "SELECT type, title, message FROM admission_notifications WHERE application_id = $1 AND type = 'GENERAL' ORDER BY created_at DESC LIMIT 1",
    )
    .bind(app_pending)
    .fetch_one(pool)
    .await?;
    assert_eq!(ntype, "GENERAL");
    assert_eq!(ntitle, "Anda dipindahkan ke Gelombang PQ2");
    assert!(nmsg.contains("Rp 250.000"));
    let moved_wave_r: Uuid =
        sqlx::query_scalar("SELECT wave_id FROM admission_applications WHERE id = $1")
            .bind(app_rej_pay)
            .fetch_one(pool)
            .await?;
    assert_eq!(moved_wave_r, w2);
    Ok(())
}

async fn assert_rollover_notifications_and_cancel(
    pool: &PgPool,
    h: &Harness,
    w2: Uuid,
    app_pending: Uuid,
    app_unpaid: Uuid,
    app_rej_pay: Uuid,
) -> TestResult {
    assert_rollover_notifications(pool, w2, app_pending, app_rej_pay).await?;
    let (s_can, can_json) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/payments/{app_unpaid}/cancel"),
        Some("admin-token"),
        Some(json!({ "note": "Salah nominal" })),
    )
    .await?;
    assert_eq!(s_can, StatusCode::CREATED);
    assert_eq!(can_json["data"]["status"], "PENDING");

    sqlx::query("UPDATE admission_payments SET status = 'VERIFIED' WHERE application_id = $1")
        .bind(app_unpaid)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE admission_applications SET status = 'ACCEPTED' WHERE id = $1")
        .bind(app_unpaid)
        .execute(pool)
        .await?;
    let (s_can_decided, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/payments/{app_unpaid}/cancel"),
        Some("admin-token"),
        Some(json!({ "note": "Late" })),
    )
    .await?;
    assert_eq!(s_can_decided, StatusCode::CONFLICT);
    assert_ne!(h.audit.actions()?, Vec::<String>::new());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_queue_eligible_add_verify_rollover_and_cancel_work(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let s3 = MockServer::start().await;
    mount_s3_put_ok(&s3).await;
    let ay_id = Uuid::new_v4();
    let w1 = seed_wave(&pool, ay_id, "PQ1", -10, 1, 100_000).await?;
    let w2 = seed_wave(&pool, ay_id, "PQ2", 5, 5, 250_000).await?;
    let bank_id = seed_bank_account(&pool).await?;
    let (app_pending, _) =
        seed_app_with_payment(&pool, w1, "PQ1-0001", "Ahmad", "SUBMITTED", "PENDING", true).await?;
    let (app_unpaid, _) =
        seed_app_with_payment(&pool, w1, "PQ1-0002", "Budi", "DRAFT", "UNPAID", false).await?;
    let (app_rej_pay, _) = seed_app_with_payment(
        &pool,
        w1,
        "PQ1-0003",
        "Citra",
        "REVISION_NEEDED",
        "REJECTED",
        true,
    )
    .await?;
    let h = build_harness(pool.clone(), &upstream.uri(), None, Some(&s3.uri()));

    assert_queue_eligible_add(&h, bank_id, app_pending, app_unpaid).await?;
    assert_rollover_notifications_and_cancel(&pool, &h, w2, app_pending, app_unpaid, app_rej_pay)
        .await?;

    let (s_bad_rej, _) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/payments/{app_pending}/verify"),
        Some("admin-token"),
        Some(json!({ "status": "REJECTED", "note": "   " })),
    )
    .await?;
    assert_eq!(s_bad_rej, StatusCode::BAD_REQUEST);
    let (s_rej, rej_json) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/payments/{app_pending}/verify"),
        Some("admin-token"),
        Some(json!({ "status": "REJECTED", "note": "Bukti buram" })),
    )
    .await?;
    assert_eq!(s_rej, StatusCode::OK);
    assert_eq!(rej_json["data"]["status"], "REJECTED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_payment_verify_and_full_wave_add_work(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let s3 = MockServer::start().await;
    mount_s3_put_ok(&s3).await;
    let ay_id = Uuid::new_v4();
    let w1 = seed_wave(&pool, ay_id, "CONC", -5, 1, 100_000).await?;
    let bank_id = seed_bank_account(&pool).await?;
    let (app1, _) =
        seed_app_with_payment(&pool, w1, "CONC-0001", "Satu", "SUBMITTED", "PENDING", true).await?;
    let (app2, _) =
        seed_app_with_payment(&pool, w1, "CONC-0002", "Dua", "SUBMITTED", "PENDING", true).await?;
    let (app3, _) =
        seed_app_with_payment(&pool, w1, "CONC-0003", "Tiga", "DRAFT", "UNPAID", false).await?;
    let h = build_harness(pool.clone(), &upstream.uri(), None, Some(&s3.uri()));

    let u1 = format!("/admissions/payments/{app1}/verify");
    let u2 = format!("/admissions/payments/{app2}/verify");
    let r1 = send_json(
        &h.router,
        Method::PATCH,
        &u1,
        Some("admin-token"),
        Some(json!({ "status": "VERIFIED" })),
    );
    let r2 = send_json(
        &h.router,
        Method::PATCH,
        &u2,
        Some("admin-token"),
        Some(json!({ "status": "VERIFIED" })),
    );
    let (res1, res2) = tokio::join!(r1, r2);
    let mut statuses = [res1?.0, res2?.0];
    statuses.sort_by_key(StatusCode::as_u16);
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);

    let today = admission_today(&jakarta_tz()).to_string();
    let (s_full, full_json) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/payments",
        Some("admin-token"),
        &[
            ("applicationId", &app3.to_string()),
            ("bankAccountId", &bank_id.to_string()),
            ("bankName", "BSI"),
            ("senderAccountName", "Wali Tiga"),
            ("transferDate", &today),
        ],
        Some(("bukti.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_full, StatusCode::CONFLICT);
    assert_eq!(full_json["code"], "WAVE_FULL");
    let pay3_st: String =
        sqlx::query_scalar("SELECT status FROM admission_payments WHERE application_id = $1")
            .bind(app3)
            .fetch_one(&pool)
            .await?;
    assert_eq!(pay3_st, "UNPAID");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_verify_and_reject_routes_serialize_without_double_win(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    let w1 = seed_wave(&pool, ay_id, "RACE", -5, 10, 100_000).await?;
    let h = build_harness(pool.clone(), &upstream.uri(), None, None);

    for idx in 0..5 {
        let reg = format!("RACE-{idx:04}");
        let (app_id, _) =
            seed_app_with_payment(&pool, w1, &reg, "Calon", "SUBMITTED", "PENDING", true).await?;
        let uri = format!("/admissions/payments/{app_id}/verify");
        let r_approve = send_json(
            &h.router,
            Method::PATCH,
            &uri,
            Some("admin-token"),
            Some(json!({ "status": "VERIFIED" })),
        );
        let r_reject = send_json(
            &h.router,
            Method::PATCH,
            &uri,
            Some("admin-token"),
            Some(json!({ "status": "REJECTED", "note": "Buram" })),
        );
        let (a_res, r_res) = tokio::join!(r_approve, r_reject);
        let mut statuses = [a_res?.0, r_res?.0];
        statuses.sort_by_key(StatusCode::as_u16);
        assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);

        let final_status: String =
            sqlx::query_scalar("SELECT status FROM admission_payments WHERE application_id = $1")
                .bind(app_id)
                .fetch_one(&pool)
                .await?;
        assert!(final_status == "VERIFIED" || final_status == "REJECTED");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_verify_and_reupload_serialize_without_lost_update(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let s3 = MockServer::start().await;
    mount_s3_put_ok(&s3).await;
    Mock::given(method("DELETE"))
        .and(path_regex("^/admission-test/.*"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&s3)
        .await;
    let ay_id = Uuid::new_v4();
    let w1 = seed_wave(&pool, ay_id, "REUP", -5, 10, 100_000).await?;
    let bank_id = seed_bank_account(&pool).await?;
    let today = admission_today(&jakarta_tz()).to_string();
    let h = build_harness(pool.clone(), &upstream.uri(), None, Some(&s3.uri()));

    let bank_str = bank_id.to_string();
    let pdf = valid_pdf();
    let fields = [
        ("bankName", "BSI"),
        ("bankAccountId", bank_str.as_str()),
        ("senderAccountName", "Baru"),
        ("transferDate", today.as_str()),
    ];

    for idx in 0..4 {
        let reg = format!("REUP-{idx:04}");
        let (app_id, _) =
            seed_app_with_payment(&pool, w1, &reg, "Calon", "SUBMITTED", "PENDING", true).await?;
        let u_ver = format!("/admissions/payments/{app_id}/verify");
        let u_reup = format!("/admissions/applications/{app_id}/payment");
        let r_verify = send_json(
            &h.router,
            Method::PATCH,
            &u_ver,
            Some("admin-token"),
            Some(json!({ "status": "VERIFIED" })),
        );
        let r_reup = send_multipart(
            &h.router,
            Method::PUT,
            &u_reup,
            Some("admin-token"),
            &fields,
            Some(("baru.pdf", "application/pdf", &pdf)),
        );
        let (v_res, u_res) = tokio::join!(r_verify, r_reup);
        let (vs, us) = (v_res?.0, u_res?.0);
        assert_eq!(vs, StatusCode::OK);
        assert!(us == StatusCode::CONFLICT || us == StatusCode::OK);
        let final_st: String =
            sqlx::query_scalar("SELECT status FROM admission_payments WHERE application_id = $1")
                .bind(app_id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(final_st, "VERIFIED");
    }
    Ok(())
}

async fn assert_enroll_payloads(
    student_srv: &MockServer,
    user_id: Uuid,
    grade_id: Uuid,
    classroom_id: Uuid,
    edu_id: Uuid,
) -> TestResult {
    let reqs = student_srv.received_requests().await.ok_or("no requests")?;
    let enroll_bodies: Vec<Value> = reqs
        .iter()
        .filter(|r| r.url.path() == "/students/enroll")
        .filter_map(|r| serde_json::from_slice::<Value>(&r.body).ok())
        .collect();
    let full_body = &enroll_bodies[1];
    assert_eq!(full_body["userId"], user_id.to_string());
    assert_eq!(full_body["gradeId"], grade_id.to_string());
    assert_eq!(full_body["classroomId"], classroom_id.to_string());
    assert_eq!(full_body["parents"][0]["educationId"], edu_id.to_string());
    assert_eq!(full_body["parents"][0]["income"], "BETWEEN_1M_2M");
    assert_eq!(full_body["address"]["postalCode"], "44151");

    let no_zip_body = &enroll_bodies[2];
    assert!(no_zip_body.get("address").is_none());
    Ok(())
}

async fn mount_enroll_ok(student_srv: &MockServer, student_id: Uuid) {
    Mock::given(method("POST"))
        .and(path("/students/enroll"))
        .and(bearer_token("admin-token"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "studentId": student_id, "parentsLinked": 1, "enrollmentCreated": true, "alreadyEnrolled": false }
        })))
        .up_to_n_times(1)
        .mount(student_srv)
        .await;
}

#[sqlx::test(migrations = "./migrations")]
async fn enroll_forwards_bearer_education_income_address_and_recovers_from_503(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let student_srv = MockServer::start().await;
    let (ay_id, occ_id, edu_id, student_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    mount_enroll_upstream_mocks(&upstream, ay_id, occ_id, edu_id).await;
    let w1 = seed_wave(&pool, ay_id, "EN1", -5, 10, 100_000).await?;
    let (app_no_zip, _, _) =
        seed_accepted_for_enroll(&pool, w1, "ENR-0001", "262707001", occ_id, edu_id, None).await?;
    let (app_full, user_id, grade_id) = seed_accepted_for_enroll(
        &pool,
        w1,
        "ENR-0002",
        "262707002",
        occ_id,
        edu_id,
        Some("44151"),
    )
    .await?;
    let classroom_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/students/enroll"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .mount(&student_srv)
        .await;
    let h = build_harness(
        pool.clone(),
        &upstream.uri(),
        Some(&student_srv.uri()),
        None,
    );

    let (s_503, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_full}/enroll"),
        Some("admin-token"),
        Some(json!({ "classroomId": classroom_id })),
    )
    .await?;
    assert_eq!(s_503, StatusCode::SERVICE_UNAVAILABLE);
    let mid: String = sqlx::query_scalar("SELECT status FROM admission_applications WHERE id = $1")
        .bind(app_full)
        .fetch_one(&pool)
        .await?;
    assert_eq!(mid, "ENROLLING");

    mount_enroll_ok(&student_srv, student_id).await;

    let (s_ok, ok_json) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_full}/enroll"),
        Some("admin-token"),
        Some(json!({ "classroomId": classroom_id })),
    )
    .await?;
    assert_eq!(s_ok, StatusCode::CREATED);
    assert_eq!(ok_json["data"]["status"], "ENROLLED");
    assert_eq!(ok_json["data"]["enrolledStudentId"], student_id.to_string());
    assert!(ok_json["data"]["enrolledAt"].is_string());

    mount_enroll_ok(&student_srv, Uuid::new_v4()).await;
    let (s_no_zip, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_no_zip}/enroll"),
        Some("admin-token"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(s_no_zip, StatusCode::CREATED);
    assert_enroll_payloads(&student_srv, user_id, grade_id, classroom_id, edu_id).await
}

#[sqlx::test(migrations = "./migrations")]
async fn enroll_timeout_leaves_enrolling_and_recovers_on_retry(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let student_srv = MockServer::start().await;
    let (ay_id, occ_id, edu_id, sid) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    mount_enroll_upstream_mocks(&upstream, ay_id, occ_id, edu_id).await;
    let w1 = seed_wave(&pool, ay_id, "ENT", -5, 10, 100_000).await?;
    let (app_id, _, _) =
        seed_accepted_for_enroll(&pool, w1, "ENT-0001", "262707009", occ_id, edu_id, None).await?;
    Mock::given(method("POST"))
        .and(path("/students/enroll"))
        .respond_with(ResponseTemplate::new(201).set_delay(Duration::from_millis(800)))
        .up_to_n_times(1)
        .mount(&student_srv)
        .await;
    let h = build_harness(
        pool.clone(),
        &upstream.uri(),
        Some(&student_srv.uri()),
        None,
    );

    let (s_to, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_id}/enroll"),
        Some("admin-token"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(s_to, StatusCode::SERVICE_UNAVAILABLE);
    let mid: String = sqlx::query_scalar("SELECT status FROM admission_applications WHERE id = $1")
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(mid, "ENROLLING");

    Mock::given(method("POST"))
        .and(path("/students/enroll"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "studentId": sid, "parentsLinked": 1, "enrollmentCreated": true, "alreadyEnrolled": true }
        })))
        .mount(&student_srv)
        .await;
    let (s_ok, ok_json) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_id}/enroll"),
        Some("admin-token"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(s_ok, StatusCode::CREATED);
    assert_eq!(ok_json["data"]["status"], "ENROLLED");
    assert_eq!(ok_json["data"]["student"]["alreadyEnrolled"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enroll_rejects_mismatched_nis_on_enrolling_retry_and_preserves_verified_nis(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let student_srv = MockServer::start().await;
    let (ay_id, occ_id, edu_id, sid) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    mount_enroll_upstream_mocks(&upstream, ay_id, occ_id, edu_id).await;
    let w1 = seed_wave(&pool, ay_id, "ERM", -5, 10, 100_000).await?;
    let (app_enr, _, _) =
        seed_accepted_for_enroll(&pool, w1, "ERM-0001", "262707011", occ_id, edu_id, None).await?;
    let (app_ver, _, _) =
        seed_accepted_for_enroll(&pool, w1, "ERM-0002", "262707012", occ_id, edu_id, None).await?;
    sqlx::query("UPDATE admission_applications SET status = 'VERIFIED', nis = NULL WHERE id = $1")
        .bind(app_ver)
        .execute(&pool)
        .await?;

    Mock::given(method("POST"))
        .and(path("/students/enroll"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .mount(&student_srv)
        .await;
    let h = build_harness(
        pool.clone(),
        &upstream.uri(),
        Some(&student_srv.uri()),
        None,
    );

    let (s_ver, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_ver}/enroll"),
        Some("admin-token"),
        Some(json!({ "nis": "262707888" })),
    )
    .await?;
    assert_eq!(s_ver, StatusCode::CONFLICT);
    let ver_nis: Option<String> =
        sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
            .bind(app_ver)
            .fetch_one(&pool)
            .await?;
    assert_eq!(ver_nis, None);

    let (s_503, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_enr}/enroll"),
        Some("admin-token"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(s_503, StatusCode::SERVICE_UNAVAILABLE);

    let (s_mismatch, mismatch_json) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_enr}/enroll"),
        Some("admin-token"),
        Some(json!({ "nis": "262707999" })),
    )
    .await?;
    assert_eq!(s_mismatch, StatusCode::CONFLICT);
    assert_eq!(mismatch_json["code"], "NIS_FIXED");
    let kept_nis: Option<String> =
        sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
            .bind(app_enr)
            .fetch_one(&pool)
            .await?;
    assert_eq!(kept_nis.as_deref(), Some("262707011"));

    mount_enroll_ok(&student_srv, sid).await;
    let (s_ok, ok_json) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_enr}/enroll"),
        Some("admin-token"),
        Some(json!({ "nis": "262707011" })),
    )
    .await?;
    assert_eq!(s_ok, StatusCode::CREATED);
    assert_eq!(ok_json["data"]["status"], "ENROLLED");
    assert_eq!(ok_json["data"]["nis"], "262707011");
    Ok(())
}

async fn mount_admin_detail_mocks(
    upstream: &MockServer,
    ay_id: Uuid,
    user_id: Uuid,
    religion_id: Uuid,
) {
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(upstream)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/accounts/{user_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": user_id, "username": "santri@test.id", "lastLoginAt": null }
        })))
        .mount(upstream)
        .await;
    Mock::given(method("POST"))
        .and(path("/religions/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": religion_id, "name": "Islam" }]
        })))
        .mount(upstream)
        .await;
}

async fn seed_inactive_uploaded_doc(pool: &PgPool, app_id: Uuid) -> Result<String, sqlx::Error> {
    let dt_id = Uuid::new_v4();
    let fid = Uuid::new_v4();
    let code = "LEGACY_INACTIVE";
    sqlx::query(
        "INSERT INTO admission_document_types (id, code, name, is_required, requirement, sort_order, is_active) \
         VALUES ($1, $2, 'Berkas Lama', false, 'OPTIONAL', 99, false)",
    )
    .bind(dt_id)
    .bind(code)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
         VALUES ($1, $2, 'old.pdf', 'old.pdf', 'application/pdf', 10, 'admission/documents/old.pdf')",
    )
    .bind(fid)
    .bind(app_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_documents (application_id, document_type_id, file_id, status) \
         VALUES ($1, $2, $3, 'PENDING')",
    )
    .bind(app_id)
    .bind(dt_id)
    .bind(fid)
    .execute(pool)
    .await?;
    Ok(code.to_owned())
}

async fn assert_stats_and_list(h: &Harness, ay_id: Uuid, app1: Uuid) -> TestResult {
    let (s_stats, stats) = send_json(
        &h.router,
        Method::GET,
        &format!("/admissions/stats?academicYearId={ay_id}"),
        Some("read-only-token"),
        None,
    )
    .await?;
    assert_eq!(s_stats, StatusCode::OK);
    assert_eq!(stats["data"]["total"], 2);
    assert_eq!(stats["data"]["waves"][0]["filled"], 1);
    assert_eq!(stats["data"]["waves"][0]["quotaFillRate"], 1.0);

    let (s_list, list) = send_json(
        &h.router,
        Method::GET,
        "/admissions/applications?search=Zaki",
        Some("read-only-token"),
        None,
    )
    .await?;
    assert_eq!(s_list, StatusCode::OK);
    assert_eq!(list["data"][0]["id"], app1.to_string());
    Ok(())
}

async fn assert_stats_list_and_detail(
    h: &Harness,
    ay_id: Uuid,
    app1: Uuid,
    app2: Uuid,
    inactive_code: &str,
) -> TestResult {
    assert_stats_and_list(h, ay_id, app1).await?;

    let (s_det1, det1) = send_json(
        &h.router,
        Method::GET,
        &format!("/admissions/applications/{app1}"),
        Some("read-only-token"),
        None,
    )
    .await?;
    assert_eq!(s_det1, StatusCode::OK);
    assert_eq!(det1["data"]["duplicateNikCount"], 1);
    assert_eq!(det1["data"]["waveIsFull"], false);
    assert_eq!(det1["data"]["user"]["username"], "santri@test.id");
    assert_eq!(det1["data"]["religion"]["name"], "Islam");

    let (s_det2, det2) = send_json(
        &h.router,
        Method::GET,
        &format!("/admissions/applications/{app2}"),
        Some("read-only-token"),
        None,
    )
    .await?;
    assert_eq!(s_det2, StatusCode::OK);
    assert_eq!(det2["data"]["waveIsFull"], true);
    let has_inactive = det2["data"]["documentTypes"]
        .as_array()
        .is_some_and(|arr| arr.iter().any(|t| t["code"] == inactive_code));
    assert!(has_inactive);
    Ok(())
}

async fn assert_verify_and_decision_race(h: &Harness, app1: Uuid, app2: Uuid) -> TestResult {
    let (s_ver, ver) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app1}/verify"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_ver, StatusCode::CREATED);
    assert_eq!(ver["data"]["status"], "VERIFIED");
    assert_eq!(ver["data"]["verifiedByName"], staff_name(h.admin_id));
    assert_eq!(ver["data"]["decidedByName"], Value::Null);

    let u_acc = format!("/admissions/applications/{app1}/accept");
    let u_rej = format!("/admissions/applications/{app1}/reject");
    let r_acc = send_json(
        &h.router,
        Method::POST,
        &u_acc,
        Some("admin-token"),
        Some(json!({ "note": "Lulus" })),
    );
    let r_rej = send_json(
        &h.router,
        Method::POST,
        &u_rej,
        Some("admin-token"),
        Some(json!({ "reason": "Batal" })),
    );
    let (acc_res, rej_res) = tokio::join!(r_acc, r_rej);
    let mut race = [acc_res?.0, rej_res?.0];
    race.sort_by_key(StatusCode::as_u16);
    assert_eq!(race, [StatusCode::CREATED, StatusCode::CONFLICT]);

    let (s_rej2, rej2) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app2}/reject"),
        Some("admin-token"),
        Some(json!({ "reason": "Dokumen tidak valid" })),
    )
    .await?;
    assert_eq!(s_rej2, StatusCode::CREATED);
    assert_eq!(rej2["data"]["status"], "REJECTED");
    assert_eq!(rej2["data"]["decidedByName"], staff_name(h.admin_id));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_stats_list_detail_actions_and_permissions_work(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let s3 = MockServer::start().await;
    mount_s3_put_ok(&s3).await;
    let (ay_id, religion_id) = (Uuid::new_v4(), Uuid::new_v4());
    let w1 = seed_wave(&pool, ay_id, "ADM1", -5, 1, 100_000).await?;
    let (app1, user1) = seed_app_with_payment(
        &pool,
        w1,
        "ADM1-0001",
        "Zaki",
        "SUBMITTED",
        "VERIFIED",
        true,
    )
    .await?;
    let (app2, _) = seed_app_with_payment(
        &pool,
        w1,
        "ADM1-0002",
        "Yusuf",
        "SUBMITTED",
        "PENDING",
        true,
    )
    .await?;
    sqlx::query("UPDATE admission_applications SET nik = '3201000000000009', religion_id = $2 WHERE id = $1")
        .bind(app1)
        .bind(religion_id)
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE admission_applications SET nik = '3201000000000009' WHERE id = $1")
        .bind(app2)
        .execute(&pool)
        .await?;
    seed_verified_docs_and_payment(&pool, app1).await?;
    let inactive_code = seed_inactive_uploaded_doc(&pool, app2).await?;
    mount_admin_detail_mocks(&upstream, ay_id, user1, religion_id).await;
    let h = build_harness(pool.clone(), &upstream.uri(), None, Some(&s3.uri()));

    for (m, u) in [
        (
            Method::POST,
            format!("/admissions/applications/{app1}/verify"),
        ),
        (
            Method::POST,
            format!("/admissions/applications/{app1}/accept"),
        ),
        (
            Method::POST,
            format!("/admissions/applications/{app1}/enroll"),
        ),
    ] {
        let (st, _) = send_json(&h.router, m, &u, Some("read-only-token"), Some(json!({}))).await?;
        assert_eq!(st, StatusCode::FORBIDDEN);
    }
    assert_stats_list_and_detail(&h, ay_id, app1, app2, &inactive_code).await?;
    assert_verify_and_decision_race(&h, app1, app2).await?;
    let _ = h.admin_id;
    Ok(())
}

async fn create_assisted_app_and_form(
    h: &Harness,
    w1: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (s_reg, reg) = send_json(
        &h.router,
        Method::POST,
        "/admissions/applications",
        Some("admin-token"),
        Some(json!({
            "fullName": "Santri Dibantu",
            "email": "bantu@example.com",
            "password": "Password123!",
            "passwordConfirm": "Password123!",
            "waveId": w1
        })),
    )
    .await?;
    assert_eq!(s_reg, StatusCode::CREATED);
    let app_id = Uuid::parse_str(reg["data"]["id"].as_str().ok_or("id")?)?;
    let (s_form, form) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/applications/{app_id}/form"),
        Some("admin-token"),
        Some(json!({ "nickname": "Bantu" })),
    )
    .await?;
    assert_eq!(s_form, StatusCode::OK);
    assert_eq!(form["data"]["nickname"], "Bantu");
    Ok(app_id)
}

async fn setup_assisted_application(
    h: &Harness,
    w1: Uuid,
    bank_id: Uuid,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let app_id = create_assisted_app_and_form(h, w1).await?;
    let (s_att, _) = send_multipart(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_id}/attachments"),
        Some("admin-token"),
        &[],
        Some(("lampiran.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_att, StatusCode::CREATED);

    let (s_doc, doc) = send_multipart(
        &h.router,
        Method::PUT,
        &format!("/admissions/applications/{app_id}/documents/FAMILY_CARD"),
        Some("admin-token"),
        &[],
        Some(("kk.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_doc, StatusCode::OK);
    let doc_id = Uuid::parse_str(doc["data"]["id"].as_str().ok_or("doc id")?)?;

    let today = admission_today(&jakarta_tz()).to_string();
    let (s_pay, _) = send_multipart(
        &h.router,
        Method::PUT,
        &format!("/admissions/applications/{app_id}/payment"),
        Some("admin-token"),
        &[
            ("bankName", "BSI"),
            ("bankAccountId", &bank_id.to_string()),
            ("senderAccountName", "Wali"),
            ("transferDate", &today),
        ],
        Some(("pay.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_pay, StatusCode::OK);
    Ok((app_id, doc_id))
}

async fn verify_assisted_docs(h: &Harness, app_id: Uuid, doc_id: Uuid) -> TestResult {
    let (s_vdoc, vdoc) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/applications/{app_id}/documents/{doc_id}/verify"),
        Some("admin-token"),
        Some(json!({ "status": "APPROVED" })),
    )
    .await?;
    assert_eq!(s_vdoc, StatusCode::OK);
    assert_eq!(vdoc["data"]["status"], "APPROVED");

    let (s_late_up, late_up) = send_multipart(
        &h.router,
        Method::PUT,
        &format!("/admissions/applications/{app_id}/documents/GRADUATION_CERTIFICATE"),
        Some("admin-token"),
        &[],
        Some(("skl.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_late_up, StatusCode::OK);
    let late_id = late_up["data"]["id"].as_str().ok_or("late doc id")?;
    let (s_late_ver, late_err) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/applications/{app_id}/documents/{late_id}/verify"),
        Some("admin-token"),
        Some(json!({ "status": "APPROVED" })),
    )
    .await?;
    assert_eq!(s_late_ver, StatusCode::CONFLICT);
    assert_eq!(late_err["code"], "LATE_DOCUMENT_SEPARATE");
    Ok(())
}

async fn verify_assisted_actions(
    pool: &PgPool,
    h: &Harness,
    app_id: Uuid,
    doc_id: Uuid,
) -> TestResult {
    sqlx::query(
        "UPDATE admission_document_types \
         SET requirement = 'LATER', is_required = false, late_due_months = 6 \
         WHERE code = 'GRADUATION_CERTIFICATE'",
    )
    .execute(pool)
    .await?;
    verify_assisted_docs(h, app_id, doc_id).await?;
    let (s_vpay, vpay) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/applications/{app_id}/payment/verify"),
        Some("admin-token"),
        Some(json!({ "status": "VERIFIED" })),
    )
    .await?;
    assert_eq!(s_vpay, StatusCode::OK);
    assert_eq!(vpay["data"]["status"], "VERIFIED");

    sqlx::query("UPDATE admission_applications SET status = 'SUBMITTED' WHERE id = $1")
        .bind(app_id)
        .execute(pool)
        .await?;
    let (s_rev, rev) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_id}/request-revision"),
        Some("admin-token"),
        Some(json!({ "note": "Perbaiki alamat" })),
    )
    .await?;
    assert_eq!(s_rev, StatusCode::CREATED);
    assert_eq!(rev["data"]["status"], "REVISION_NEEDED");

    let (s_sub_bad, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/applications/{app_id}/submit"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(s_sub_bad, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assisted_registration_and_legacy_doc_revision_routes_work(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let s3 = MockServer::start().await;
    mount_s3_put_ok(&s3).await;
    let ay_id = Uuid::new_v4();
    let w1 = seed_wave(&pool, ay_id, "AST1", -5, 5, 100_000).await?;
    let bank_id = seed_bank_account(&pool).await?;
    let new_uid = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "usernameTaken": false } })),
        )
        .mount(&upstream)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(json!({ "data": { "id": new_uid } })),
        )
        .mount(&upstream)
        .await;
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(&upstream)
        .await;

    let h = build_harness(pool.clone(), &upstream.uri(), None, Some(&s3.uri()));
    let (app_id, doc_id) = setup_assisted_application(&h, w1, bank_id).await?;
    verify_assisted_actions(&pool, &h, app_id, doc_id).await
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_query_helpers_match_finance_contract(pool: PgPool) -> TestResult {
    let ay_id = Uuid::new_v4();
    let w1 = seed_wave(&pool, ay_id, "FIN1", -5, 5, 150_000).await?;
    let bank_id = seed_bank_account(&pool).await?;
    let (app_id, user_id) = seed_app_with_payment(
        &pool,
        w1,
        "FIN1-0001",
        "Zahara",
        "SUBMITTED",
        "VERIFIED",
        true,
    )
    .await?;
    sqlx::query(
        "UPDATE admission_payments SET bank_account_id = $2, transfer_date = '2026-03-01', verified_at = NOW() WHERE application_id = $1",
    )
    .bind(app_id)
    .bind(bank_id)
    .execute(&pool)
    .await?;

    let apps = admission_service::modules::applications::find_internal_applications(
        &pool,
        Some("Zahara"),
        None,
        Some(w1),
        50,
    )
    .await?;
    assert_eq!(apps.len(), 1);
    let app_json = serde_json::to_value(&apps[0])?;
    assert_eq!(app_json["registrationNumber"], "FIN1-0001");
    assert_eq!(app_json["waveName"], "Gelombang FIN1");

    let by_users = admission_service::modules::applications::find_internal_applications_by_users(
        &pool,
        &[user_id],
    )
    .await?;
    assert_eq!(by_users.len(), 1);
    assert_eq!(by_users[0].id, app_id);

    let pays = admission_service::modules::payments::find_internal_payments(
        &pool,
        &[admission_service::shared::enums::AdmissionPaymentStatus::Verified],
        50,
    )
    .await?;
    assert_eq!(pays.len(), 1);
    let pay_json = serde_json::to_value(&pays[0])?;
    assert_eq!(pay_json["amount"], 100_000);
    assert_eq!(pay_json["waveName"], "Gelombang FIN1");
    assert_eq!(pay_json["bankAccount"]["accountNumber"], "7001122334");
    assert!(pay_json["transferDate"].is_string());
    assert!(pay_json["verifiedAt"].is_string());
    Ok(())
}

#[test]
fn openapi_registers_all_21_payment_and_application_paths() -> TestResult {
    let doc = build_openapi_document();
    let expected = [
        ("/admissions/payments", "get"),
        ("/admissions/payments/eligible-applications", "get"),
        ("/admissions/payments", "post"),
        ("/admissions/payments/{applicationId}/verify", "patch"),
        ("/admissions/payments/{applicationId}/cancel", "post"),
        ("/admissions/stats", "get"),
        ("/admissions/applications", "get"),
        ("/admissions/applications", "post"),
        ("/admissions/applications/{id}", "get"),
        ("/admissions/applications/{id}/form", "patch"),
        ("/admissions/applications/{id}/submit", "post"),
        ("/admissions/applications/{id}/documents/{typeCode}", "put"),
        ("/admissions/applications/{id}/attachments", "post"),
        ("/admissions/applications/{id}/payment", "put"),
        (
            "/admissions/applications/{id}/documents/{docId}/verify",
            "patch",
        ),
        ("/admissions/applications/{id}/payment/verify", "patch"),
        ("/admissions/applications/{id}/request-revision", "post"),
        ("/admissions/applications/{id}/verify", "post"),
        ("/admissions/applications/{id}/accept", "post"),
        ("/admissions/applications/{id}/reject", "post"),
        ("/admissions/applications/{id}/enroll", "post"),
    ];
    for (p, m) in expected {
        let item = doc
            .paths
            .paths
            .get(p)
            .ok_or_else(|| format!("missing path {p}"))?;
        let has_op = match m {
            "get" => item.get.is_some(),
            "post" => item.post.is_some(),
            "patch" => item.patch.is_some(),
            "put" => item.put.is_some(),
            _ => false,
        };
        assert!(has_op, "missing {m} on {p}");
    }
    Ok(())
}
