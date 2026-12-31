use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::clients::account_provisioning::{
    AccountProvisioningPort, HttpAccountProvisioning,
};
use admission_service::clients::option_lists::OptionListKey;
use admission_service::clients::reference_lookup::{HttpReferenceLookup, ReferenceLookupPort};
use admission_service::clients::region_lookup::{HttpRegionLookup, RegionLookupPort};
use admission_service::clients::student_enrollment::{
    EnrollStudentPayload, EnrollStudentResult, StudentEnrollmentPort, StudentNis,
};
use admission_service::openapi::build_openapi_document;
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::state::AdmissionState;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use serde_json::{Value, json};
use service_kit::audit_log::{AuditLogClient, AuditLogEntry};
use service_kit::error::AppError;
use service_kit::identity::{Identity, IdentityPort};
use service_kit::password::PasswordHasher;
use service_kit::service_client::ServiceClient;
use service_kit::storage::{HttpS3Storage, ObjectStoragePort, S3StorageConfig};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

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
struct NoopAudit;

impl AuditLogClient for NoopAudit {
    fn create<'life0, 'async_trait>(
        &'life0 self,
        _entry: AuditLogEntry,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), AppError>> + Send + 'async_trait>,
    >
    where
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async { Ok(()) })
    }
}

struct StubEnrollment;

#[async_trait]
impl StudentEnrollmentPort for StubEnrollment {
    async fn enroll(
        &self,
        _: &EnrollStudentPayload,
        _: &str,
    ) -> Result<EnrollStudentResult, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
    async fn save_nis(&self, _: &[StudentNis], _: &str) -> Result<Vec<Uuid>, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
}

struct Harness {
    router: Router,
    applicant_id: Uuid,
    other_applicant_id: Uuid,
}

fn identity(user_id: Uuid, username: &str, permissions: Vec<&str>) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: username.to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: permissions.into_iter().map(str::to_owned).collect(),
    }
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

fn build_tokens(applicant_id: Uuid, other_applicant_id: Uuid) -> HashMap<String, Identity> {
    let mut tokens = HashMap::new();
    tokens.insert(
        "applicant-token".to_owned(),
        identity(applicant_id, "calon1@test.id", vec!["admissions.apply"]),
    );
    tokens.insert(
        "other-applicant-token".to_owned(),
        identity(
            other_applicant_id,
            "calon2@test.id",
            vec!["admissions.apply"],
        ),
    );
    tokens.insert(
        "plain-auth-token".to_owned(),
        identity(Uuid::new_v4(), "plain@test.id", vec![]),
    );
    tokens
}

fn build_harness(
    pool: PgPool,
    upstream_uri: &str,
    s3_uri: Option<&str>,
    rate_limit: u32,
) -> Harness {
    let applicant_id = Uuid::new_v4();
    let other_applicant_id = Uuid::new_v4();
    let client = ServiceClient::new(
        reqwest::Client::new(),
        "prov-secret".to_owned(),
        Duration::from_secs(30),
    );
    let account_provisioning: Arc<dyn AccountProvisioningPort> =
        Arc::new(HttpAccountProvisioning::new(client.clone(), upstream_uri));
    let reference_lookup: Arc<dyn ReferenceLookupPort> = Arc::new(HttpReferenceLookup::new(
        client.clone(),
        upstream_uri,
        upstream_uri,
    ));
    let region_lookup: Arc<dyn RegionLookupPort> =
        Arc::new(HttpRegionLookup::new(client, upstream_uri));
    let state = AdmissionState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        provisioning_token: "prov-secret".to_owned(),
        identity: Arc::new(StubIdentity {
            tokens: build_tokens(applicant_id, other_applicant_id),
        }),
        audit_log: Arc::new(NoopAudit),
        storage: make_storage(s3_uri.unwrap_or("http://127.0.0.1:9")),
        account_provisioning,
        reference_lookup,
        region_lookup,
        student_enrollment: Arc::new(StubEnrollment),
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), rate_limit, 0),
    };
    Harness {
        router: build_router(state),
        applicant_id,
        other_applicant_id,
    }
}

async fn send(
    router: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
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
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?.to_vec();
    Ok((status, headers, bytes))
}

async fn send_json(
    router: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (status, _, bytes) = send(router, method, uri, token, body).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

fn multipart_body(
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
    let boundary = "----admission-applicant-boundary";
    let body = multipart_body(boundary, fields, file);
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
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?.to_vec();
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

async fn seed_open_wave(
    pool: &PgPool,
    ay_id: Uuid,
    code: &str,
    quota: i32,
    fee: i64,
) -> Result<Uuid, sqlx::Error> {
    let wave_id = Uuid::new_v4();
    let today = admission_service::shared::time::admission_today(&jakarta_tz());
    let start = today.saturating_sub(jiff::Span::new().days(10));
    let end = today.saturating_add(jiff::Span::new().days(30));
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

async fn fill_wave_with_verified(
    pool: &PgPool,
    wave_id: Uuid,
    reg_no: &str,
) -> Result<(), sqlx::Error> {
    let app_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
         VALUES ($1, $2, $3, $4, 'Verified Seat', 'SUBMITTED')",
    )
    .bind(app_id)
    .bind(Uuid::new_v4())
    .bind(wave_id)
    .bind(reg_no)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, 100000, 'VERIFIED')",
    )
    .bind(app_id)
    .execute(pool)
    .await?;
    Ok(())
}

fn valid_png() -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    out.extend_from_slice(&13u32.to_be_bytes());
    out.extend_from_slice(b"IHDR");
    out.extend_from_slice(&100u32.to_be_bytes());
    out.extend_from_slice(&100u32.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0]);
    out
}

fn valid_pdf() -> Vec<u8> {
    b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n".to_vec()
}

struct GateRespond {
    user_id: Uuid,
    started_tx: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    release_rx: Mutex<mpsc::Receiver<()>>,
}

impl Respond for GateRespond {
    fn respond(&self, _request: &WireRequest) -> ResponseTemplate {
        if let Ok(mut guard) = self.started_tx.lock()
            && let Some(tx) = guard.take()
        {
            let _ = tx.send(());
        }
        if let Ok(rx) = self.release_rx.lock() {
            let _ = rx.recv_timeout(Duration::from_secs(20));
        }
        ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "message": "Success",
            "data": { "id": self.user_id }
        }))
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn grades_and_public_registration_work_with_argon2_and_rate_limit(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let grade_id = Uuid::new_v4();
    let provisioned_user_id = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path("/grades/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [
                { "id": grade_id, "level": 8, "name": "Kelas 8" }
            ]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": { "usernameTaken": false }
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "message": "Success",
            "data": { "id": provisioned_user_id }
        })))
        .mount(&server)
        .await;

    let ay_id = Uuid::new_v4();
    let wave_id = seed_open_wave(&pool, ay_id, "G1", 5, 150_000).await?;
    let h = build_harness(pool.clone(), &server.uri(), None, 2);

    let (st, grades_json) =
        send_json(&h.router, Method::GET, "/admissions/grades", None, None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(grades_json["data"][0]["id"], grade_id.to_string());
    assert_eq!(grades_json["data"][0]["level"], 8);

    let (st_pair, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/register",
        None,
        Some(json!({
            "fullName": "Ahmad Fauzi",
            "email": "ahmad@example.com",
            "password": "Password123!",
            "passwordConfirm": "Password123!",
            "admissionType": "NEW"
        })),
    )
    .await?;
    assert_eq!(st_pair, StatusCode::BAD_REQUEST);

    let (st_reg, reg_json) = send_json(
        &h.router,
        Method::POST,
        "/admissions/register",
        None,
        Some(json!({
            "fullName": "Ahmad Fauzi",
            "email": "  Ahmad@Example.COM ",
            "phone": "081234567890",
            "password": "Password123!",
            "passwordConfirm": "Password123!",
            "admissionType": "TRANSFER",
            "targetGradeId": grade_id
        })),
    )
    .await?;
    assert_eq!(st_reg, StatusCode::CREATED);
    assert_eq!(reg_json["data"]["registrationNumber"], "G1-0001");
    assert_eq!(reg_json["data"]["username"], "ahmad@example.com");

    let reqs = server.received_requests().await.ok_or("no mock requests")?;
    let account_req = reqs
        .iter()
        .find(|r| r.method == reqwest::Method::POST && r.url.path() == "/accounts")
        .ok_or("missing POST /accounts")?;
    let account_body: Value = serde_json::from_slice(&account_req.body)?;
    assert_eq!(account_body["username"], "ahmad@example.com");
    assert_eq!(account_body["roleCode"], "APPLICANT");
    let pw_hash = account_body["passwordHash"].as_str().ok_or("hash")?;
    assert!(pw_hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));

    let (grade_lvl, stored_wave_id): (Option<i32>, Uuid) = sqlx::query_as(
        "SELECT target_grade_level, wave_id FROM admission_applications WHERE user_id = $1",
    )
    .bind(provisioned_user_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(grade_lvl, Some(8));
    assert_eq!(stored_wave_id, wave_id);

    let (st_limited, headers, bytes) = send(
        &h.router,
        Method::POST,
        "/admissions/register",
        None,
        Some(json!({
            "fullName": "Budi",
            "email": "budi@example.com",
            "password": "Password123!",
            "passwordConfirm": "Password123!"
        })),
    )
    .await?;
    assert_eq!(st_limited, StatusCode::TOO_MANY_REQUESTS);
    assert!(headers.contains_key("retry-after"));
    let err_json: Value = serde_json::from_slice(&bytes)?;
    assert_eq!(err_json["code"], "TOO_MANY_REQUESTS");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn register_deprovisions_account_when_wave_fills_mid_flight(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    let wave_id = seed_open_wave(&pool, ay_id, "GRACE", 1, 100_000).await?;

    let provisioned_id = Uuid::new_v4();
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = mpsc::channel();

    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": { "usernameTaken": false }
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(GateRespond {
            user_id: provisioned_id,
            started_tx: Mutex::new(Some(started_tx)),
            release_rx: Mutex::new(release_rx),
        })
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{provisioned_id}/take-back")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let h = build_harness(pool.clone(), &server.uri(), None, 20);
    let router = h.router.clone();
    let handle = tokio::spawn(async move {
        send_json(
            &router,
            Method::POST,
            "/admissions/register",
            None,
            Some(json!({
                "fullName": "Calon Telat",
                "email": "telat@example.com",
                "password": "Password123!",
                "passwordConfirm": "Password123!"
            })),
        )
        .await
        .map_err(|e| e.to_string())
    });

    tokio::time::timeout(Duration::from_secs(15), started_rx).await??;
    fill_wave_with_verified(&pool, wave_id, "GRACE-0001").await?;
    release_tx.send(())?;

    let (status, body) = handle.await??;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "WAVE_FULL");
    server.verify().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn form_options_aggregates_all_17_lists_religions_and_active_bank_accounts(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let active_bank_id = Uuid::new_v4();
    let inactive_bank_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_bank_accounts (id, bank_name, account_number, account_holder, sort_order, is_active) \
         VALUES ($1, 'BSI', '7001122334', 'MTs 241', 1, true), ($2, 'BRI', '999999', 'Old', 2, false)",
    )
    .bind(active_bank_id)
    .bind(inactive_bank_id)
    .execute(&pool)
    .await?;

    let rel_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/religions/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [{ "id": rel_id, "name": "Islam", "isActive": true }]
        })))
        .mount(&server)
        .await;

    for key in OptionListKey::ALL {
        let oid = Uuid::new_v4();
        Mock::given(method("GET"))
            .and(path(format!("/{}/active", key.slug())))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "statusCode": 200,
                "message": "Success",
                "data": [{ "id": oid, "name": key.slug(), "isActive": true }]
            })))
            .mount(&server)
            .await;
    }

    let h = build_harness(pool, &server.uri(), None, 20);
    let (unauth, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/form-options",
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (status, json) = send_json(
        &h.router,
        Method::GET,
        "/admissions/form-options",
        Some("plain-auth-token"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let data = &json["data"];
    assert_eq!(data["bankAccounts"].as_array().map(Vec::len), Some(1));
    assert_eq!(data["bankAccounts"][0]["id"], active_bank_id.to_string());
    assert_eq!(data["religions"][0]["name"], "Islam");
    assert!(data["religions"][0].get("isActive").is_none());
    for camel in [
        "occupations",
        "educations",
        "incomeRanges",
        "financingSources",
        "disabilityTypes",
        "specialNeeds",
        "studentResidences",
        "parentResidences",
        "transportations",
        "travelDistances",
        "travelTimes",
        "parentLifeStatuses",
        "domiciles",
        "scholarshipCategories",
        "scholarshipProviderTypes",
        "competitionFields",
        "competitionLevels",
    ] {
        assert_eq!(
            data[camel].as_array().map(Vec::len),
            Some(1),
            "missing {camel}"
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn ensure_and_get_my_application_handles_permissions_idempotency_due_dates_and_full_flag(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let h = build_harness(pool.clone(), &server.uri(), None, 20);

    let (s_unauth, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/my-application",
        None,
        None,
    )
    .await?;
    assert_eq!(s_unauth, StatusCode::UNAUTHORIZED);
    let (s_forb, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/my-application",
        Some("plain-auth-token"),
        None,
    )
    .await?;
    assert_eq!(s_forb, StatusCode::FORBIDDEN);
    let (s_404, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/my-application",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_404, StatusCode::NOT_FOUND);

    let (s_no_wave, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/ensure",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_no_wave, StatusCode::CONFLICT);

    let ay_id = Uuid::new_v4();
    let wave_id = seed_open_wave(&pool, ay_id, "E1", 1, 200_000).await?;
    sqlx::query(
        "INSERT INTO admission_document_types (code, name, is_required, requirement, late_due_months, sort_order, is_active) \
         VALUES ('IJAZAH_LATE', 'Ijazah Susulan', false, 'LATER', 2, 10, true)",
    )
    .execute(&pool)
    .await?;

    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{ay_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [{
                "id": Uuid::new_v4(),
                "academicYearId": ay_id,
                "typeCode": "ODD",
                "sequence": 1,
                "academicYearName": "2026/2027",
                "startDate": "2026-07-01",
                "endDate": "2026-12-20"
            }]
        })))
        .mount(&server)
        .await;

    let (s_create, ensured1) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/ensure",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_create, StatusCode::CREATED);
    assert_eq!(ensured1["data"]["fullName"], "");
    assert_eq!(ensured1["data"]["registrationNumber"], "E1-0001");
    assert_eq!(ensured1["data"]["payment"]["status"], "UNPAID");
    assert_eq!(ensured1["data"]["payment"]["amount"], 200_000);
    assert_eq!(ensured1["data"]["waveIsFull"], false);
    assert_eq!(
        ensured1["data"]["wave"]["academicYear"]["name"],
        "2026/2027"
    );
    let doc_types = ensured1["data"]["documentTypes"]
        .as_array()
        .ok_or("docTypes")?;
    let late_dt = doc_types
        .iter()
        .find(|d| d["code"] == "IJAZAH_LATE")
        .ok_or("missing late dt")?;
    assert_eq!(late_dt["dueDate"], "2026-09-01T16:59:59.999Z");

    let (s_repeat, ensured2) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/ensure",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_repeat, StatusCode::OK);
    assert_eq!(ensured2["data"]["id"], ensured1["data"]["id"]);

    fill_wave_with_verified(&pool, wave_id, "E1-0099").await?;
    let (s_get, my_json) = send_json(
        &h.router,
        Method::GET,
        "/admissions/my-application",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_get, StatusCode::OK);
    assert_eq!(my_json["data"]["waveIsFull"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn update_uploads_submit_and_auto_verify_flow(pool: PgPool) -> TestResult {
    let upstream = MockServer::start().await;
    let s3 = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path_regex("^/admission-test/.*"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&s3)
        .await;

    let ay_id = Uuid::new_v4();
    let _wave_id = seed_open_wave(&pool, ay_id, "U1", 10, 150_000).await?;
    let bank_id = Uuid::new_v4();
    let inactive_bank_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_bank_accounts (id, bank_name, account_number, account_holder, is_active) \
         VALUES ($1, 'BSI', '7123456', 'MTs 241', true), ($2, 'Mandiri', '1111', 'Old', false)",
    )
    .bind(bank_id)
    .bind(inactive_bank_id)
    .execute(&pool)
    .await?;

    let opt_alive = Uuid::new_v4();
    let opt_dead = Uuid::new_v4();
    let opt_active = Uuid::new_v4();
    let opt_inactive = Uuid::new_v4();
    let opt_kip = Uuid::new_v4();
    let opt_non_kip = Uuid::new_v4();
    let religion_id = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(&upstream)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{ay_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": []
        })))
        .mount(&upstream)
        .await;

    for key in OptionListKey::ALL {
        let payload = match key {
            OptionListKey::ParentLifeStatuses => json!([
                { "id": opt_alive, "name": "Masih hidup", "isActive": true },
                { "id": opt_dead, "name": "Sudah meninggal", "isActive": true }
            ]),
            OptionListKey::ScholarshipCategories => json!([
                { "id": opt_kip, "name": "KIP/PIP", "isActive": true },
                { "id": opt_non_kip, "name": "Prestasi", "isActive": true }
            ]),
            OptionListKey::Transportations => json!([
                { "id": opt_active, "name": "Sepeda", "isActive": true },
                { "id": opt_inactive, "name": "Delman", "isActive": false }
            ]),
            _ => json!([
                { "id": opt_active, "name": "Pilihan Aktif", "isActive": true }
            ]),
        };
        Mock::given(method("POST"))
            .and(path(format!("/{}/by-ids", key.slug())))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "statusCode": 200,
                "message": "Success",
                "data": payload
            })))
            .mount(&upstream)
            .await;
    }

    Mock::given(method("POST"))
        .and(path("/regions/by-codes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [
                { "code": "32", "name": "JAWA BARAT", "level": "PROVINCE", "parentCode": null },
                { "code": "32.04", "name": "KAB. BANDUNG", "level": "REGENCY", "parentCode": "32" },
                { "code": "32.04.10", "name": "SOREANG", "level": "DISTRICT", "parentCode": "32.04" },
                { "code": "32.04.10.2001", "name": "PARUNGSERAB", "level": "VILLAGE", "parentCode": "32.04.10" },
                { "code": "31", "name": "DKI JAKARTA", "level": "PROVINCE", "parentCode": null }
            ]
        })))
        .mount(&upstream)
        .await;

    let h = build_harness(pool.clone(), &upstream.uri(), Some(&s3.uri()), 20);

    let (s_ens, ensured) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/ensure",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_ens, StatusCode::CREATED);
    let my_app_id = Uuid::parse_str(ensured["data"]["id"].as_str().ok_or("id")?)?;

    let (s_other_ens, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/ensure",
        Some("other-applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_other_ens, StatusCode::CREATED);
    let (s_other_att, other_att) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/my-application/attachments",
        Some("other-applicant-token"),
        &[],
        Some(("other.png", "image/png", &valid_png())),
    )
    .await?;
    assert_eq!(s_other_att, StatusCode::CREATED);
    let other_file_id = Uuid::parse_str(other_att["data"]["id"].as_str().ok_or("other att")?)?;

    let (s_bad_att, _) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/my-application/attachments",
        Some("applicant-token"),
        &[],
        Some(("bad.png", "image/png", b"<html>not-png</html>")),
    )
    .await?;
    assert_eq!(s_bad_att, StatusCode::BAD_REQUEST);

    let (s_att, my_att) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/my-application/attachments",
        Some("applicant-token"),
        &[],
        Some(("sertifikat.png", "image/png", &valid_png())),
    )
    .await?;
    assert_eq!(s_att, StatusCode::CREATED);
    let my_att_id = Uuid::parse_str(my_att["data"]["id"].as_str().ok_or("att id")?)?;

    let (s_bad_opt, _) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({ "transportationId": opt_inactive })),
    )
    .await?;
    assert_eq!(s_bad_opt, StatusCode::BAD_REQUEST);

    let (s_bad_kip, _) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({
            "scholarships": [{
                "year": 2025,
                "categoryId": opt_kip,
                "scholarshipName": "PIP",
                "providerName": "Kemendikbud",
                "providerTypeId": opt_active
            }]
        })),
    )
    .await?;
    assert_eq!(s_bad_kip, StatusCode::BAD_REQUEST);

    let (s_bad_reg, _) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({
            "provinceCode": "32",
            "regencyCode": "32.04",
            "districtCode": "32.04.10",
            "villageCode": "31"
        })),
    )
    .await?;
    assert_eq!(s_bad_reg, StatusCode::BAD_REQUEST);

    let (s_bad_file, _) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({
            "achievements": [{
                "year": 2025,
                "competitionName": "OSN",
                "competitionFieldId": opt_active,
                "competitionLevelId": opt_active,
                "rank": "Juara 1",
                "fileId": other_file_id
            }]
        })),
    )
    .await?;
    assert_eq!(s_bad_file, StatusCode::BAD_REQUEST);

    sqlx::query("UPDATE admission_applications SET transportation_id = $2 WHERE id = $1")
        .bind(my_app_id)
        .bind(opt_inactive)
        .execute(&pool)
        .await?;

    let (s_patch, patched) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({
            "fullName": "Ahmad Siswa",
            "gender": "MALE",
            "birthPlace": "Bandung",
            "birthDate": "2013-04-12",
            "nik": "3204101204130001",
            "nisn": "0134567890",
            "religionId": religion_id,
            "phone": "081234567890",
            "street": "Jl. Pesantren No. 1",
            "rt": "01",
            "rw": "02",
            "postalCode": "40911",
            "provinceCode": "32",
            "regencyCode": "32.04",
            "districtCode": "32.04.10",
            "villageCode": "32.04.10.2001",
            "studentResidenceId": opt_active,
            "travelDistanceId": opt_active,
            "travelTimeId": opt_active,
            "transportationId": opt_inactive,
            "financingSourceId": opt_active,
            "previousSchoolName": "MI Al-Ikhlash",
            "previousSchoolNpsn": "60708912",
            "graduationYear": 2026,
            "parents": [
                {
                    "relation": "FATHER",
                    "name": "Budi",
                    "nik": "3204101204800001",
                    "birthPlace": "Bandung",
                    "birthDate": "1980-04-12",
                    "phone": "081234567891",
                    "occupationId": opt_active,
                    "educationId": opt_active,
                    "lifeStatusId": opt_alive,
                    "sameAddressAsStudent": true,
                    "isPrimary": true
                },
                {
                    "relation": "MOTHER",
                    "name": "Siti",
                    "nik": "3204101204820002",
                    "lifeStatusId": opt_alive,
                    "sameAddressAsStudent": false,
                    "street": "Jl. Ibu",
                    "provinceCode": "31"
                },
                {
                    "relation": "GUARDIAN",
                    "name": "Paman",
                    "sameAddressAsStudent": true
                }
            ],
            "achievements": [{
                "year": 2025,
                "competitionName": "OSN IPA",
                "competitionFieldId": opt_active,
                "competitionLevelId": opt_active,
                "rank": "Juara 1",
                "fileId": my_att_id
            }],
            "scholarships": [
                {
                    "year": 2025,
                    "categoryId": opt_kip,
                    "scholarshipName": "KIP",
                    "providerName": "Kemendikbud",
                    "providerTypeId": opt_active,
                    "kipNumber": " KIP-777 ",
                    "amount": 450_000
                },
                {
                    "year": 2024,
                    "categoryId": opt_non_kip,
                    "scholarshipName": "Beasiswa Lokal",
                    "providerName": "Yayasan",
                    "providerTypeId": opt_active,
                    "kipNumber": "SHOULD-CLEAR"
                }
            ]
        })),
    )
    .await?;
    assert_eq!(s_patch, StatusCode::OK);
    let pdata = &patched["data"];
    assert_eq!(pdata["province"], "JAWA BARAT");
    assert_eq!(pdata["city"], "KAB. BANDUNG");
    assert_eq!(pdata["district"], "SOREANG");
    assert_eq!(pdata["village"], "PARUNGSERAB");
    assert_eq!(pdata["parents"].as_array().map(Vec::len), Some(2));
    assert_eq!(pdata["parents"][0]["village"], "PARUNGSERAB");
    assert_eq!(pdata["parents"][1]["province"], "DKI JAKARTA");
    assert_eq!(pdata["scholarships"][0]["kipNumber"], "KIP-777");
    assert_eq!(pdata["scholarships"][1]["kipNumber"], Value::Null);

    let (s_shared, shared_resp) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({
            "street": "Jl. Pesantren Baru No. 2",
            "provinceCode": "",
            "regencyCode": "",
            "districtCode": "",
            "villageCode": ""
        })),
    )
    .await?;
    assert_eq!(s_shared, StatusCode::OK);
    let sdata = &shared_resp["data"];
    assert_eq!(sdata["province"], "JAWA BARAT");
    assert_eq!(sdata["village"], "PARUNGSERAB");
    assert_eq!(sdata["parents"][0]["street"], "Jl. Pesantren Baru No. 2");
    assert_eq!(sdata["parents"][1]["street"], "Jl. Ibu");

    let (s_submit_missing_docs, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/submit",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_submit_missing_docs, StatusCode::BAD_REQUEST);

    let (s_unk_doc, _) = send_multipart(
        &h.router,
        Method::PUT,
        "/admissions/my-application/documents/NO_SUCH_TYPE",
        Some("applicant-token"),
        &[],
        Some(("kk.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_unk_doc, StatusCode::NOT_FOUND);

    for code in ["FAMILY_CARD", "BIRTH_CERTIFICATE", "PHOTO"] {
        let (s_doc, doc_json) = send_multipart(
            &h.router,
            Method::PUT,
            &format!("/admissions/my-application/documents/{code}"),
            Some("applicant-token"),
            &[],
            Some((&format!("{code}.pdf"), "application/pdf", &valid_pdf())),
        )
        .await?;
        assert_eq!(s_doc, StatusCode::OK);
        assert_eq!(doc_json["data"]["status"], "PENDING");
        assert!(
            doc_json["data"]["file"]["storageKey"]
                .as_str()
                .is_some_and(|k| k.starts_with(&format!("admission/documents/{code}/")))
        );
    }

    let (s_submit, submitted) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/submit",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_submit, StatusCode::CREATED);
    assert_eq!(submitted["data"]["status"], "SUBMITTED");
    assert!(submitted["data"]["submittedAt"].is_string());

    let (s_patch_submitted, _) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({ "nickname": "Ahm" })),
    )
    .await?;
    assert_eq!(s_patch_submitted, StatusCode::CONFLICT);

    let today_str = admission_service::shared::time::admission_today(&jakarta_tz()).to_string();
    let future_str = admission_service::shared::time::admission_today(&jakarta_tz())
        .saturating_add(jiff::Span::new().days(1))
        .to_string();

    let (s_future_pay, _) = send_multipart(
        &h.router,
        Method::PUT,
        "/admissions/my-application/payment",
        Some("applicant-token"),
        &[
            ("bankName", "BSI"),
            ("bankAccountId", &bank_id.to_string()),
            ("senderAccountName", "Budi"),
            ("transferDate", &future_str),
        ],
        Some(("bukti.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_future_pay, StatusCode::BAD_REQUEST);

    let (s_inactive_pay, _) = send_multipart(
        &h.router,
        Method::PUT,
        "/admissions/my-application/payment",
        Some("applicant-token"),
        &[
            ("bankName", "Mandiri"),
            ("bankAccountId", &inactive_bank_id.to_string()),
            ("senderAccountName", "Budi"),
            ("transferDate", &today_str),
        ],
        Some(("bukti.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_inactive_pay, StatusCode::BAD_REQUEST);

    let (s_pay, pay_json) = send_multipart(
        &h.router,
        Method::PUT,
        "/admissions/my-application/payment",
        Some("applicant-token"),
        &[
            ("bankName", "BSI"),
            ("bankAccountId", &bank_id.to_string()),
            ("senderAccountName", "Budi"),
            ("transferDate", &today_str),
        ],
        Some(("bukti.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_pay, StatusCode::OK);
    assert_eq!(pay_json["data"]["status"], "PENDING");
    assert_eq!(
        pay_json["data"]["transferDate"],
        format!("{today_str}T00:00:00Z")
    );
    assert!(
        pay_json["data"]["proofFile"]["storageKey"]
            .as_str()
            .is_some_and(|k| k.starts_with("admission/payments/"))
    );

    sqlx::query("UPDATE admission_applications SET status = 'REVISION_NEEDED' WHERE id = $1")
        .bind(my_app_id)
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE admission_documents SET status = 'APPROVED' WHERE application_id = $1")
        .bind(my_app_id)
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE admission_payments SET status = 'VERIFIED' WHERE application_id = $1")
        .bind(my_app_id)
        .execute(&pool)
        .await?;

    let (s_pay_verified, _) = send_multipart(
        &h.router,
        Method::PUT,
        "/admissions/my-application/payment",
        Some("applicant-token"),
        &[
            ("bankName", "BSI"),
            ("bankAccountId", &bank_id.to_string()),
            ("senderAccountName", "Budi"),
            ("transferDate", &today_str),
        ],
        Some(("bukti.pdf", "application/pdf", &valid_pdf())),
    )
    .await?;
    assert_eq!(s_pay_verified, StatusCode::CONFLICT);

    let (s_resubmit, resubmitted) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/submit",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_resubmit, StatusCode::CREATED);
    assert_eq!(resubmitted["data"]["status"], "VERIFIED");
    assert!(resubmitted["data"]["verifiedAt"].is_string());

    let _ = h.applicant_id;
    let _ = h.other_applicant_id;
    Ok(())
}

async fn mount_patch_mocks(server: &MockServer, ay_id: Uuid, opt_id: Uuid, alive_id: Uuid) {
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/regions/by-codes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": [
                { "code": "32", "name": "JAWA BARAT", "level": "PROVINCE", "parentCode": null },
                { "code": "32.04", "name": "KAB. BANDUNG", "level": "REGENCY", "parentCode": "32" },
                { "code": "32.04.10", "name": "SOREANG", "level": "DISTRICT", "parentCode": "32.04" },
                { "code": "32.04.10.2001", "name": "PARUNGSERAB", "level": "VILLAGE", "parentCode": "32.04.10" }
            ]
        })))
        .mount(server)
        .await;
    for key in OptionListKey::ALL {
        let payload = if key == OptionListKey::ParentLifeStatuses {
            json!([{ "id": alive_id, "name": "Masih hidup", "isActive": true }])
        } else {
            json!([{ "id": opt_id, "name": "Aktif", "isActive": true }])
        };
        Mock::given(method("POST"))
            .and(path(format!("/{}/by-ids", key.slug())))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "statusCode": 200,
                "message": "Success",
                "data": payload
            })))
            .mount(server)
            .await;
    }
}

async fn seed_required_docs(pool: &PgPool, app_id: Uuid) -> Result<(), sqlx::Error> {
    let fid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
         VALUES ($1,$2,'doc.pdf','doc.pdf','application/pdf',100,'admission/documents/test.pdf')",
    )
    .bind(fid)
    .bind(app_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_documents (application_id, document_type_id, file_id, status) \
         SELECT $1, id, $2, 'PENDING' FROM admission_document_types \
         WHERE requirement = 'REQUIRED' AND is_active = true",
    )
    .bind(app_id)
    .bind(fid)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_complete_draft(
    pool: &PgPool,
    user_id: Uuid,
    wave_id: Uuid,
    opt_id: Uuid,
    alive_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let app_id = Uuid::new_v4();
    let bdate = jiff::civil::date(2013, 4, 12);
    sqlx::query(
        "INSERT INTO admission_applications \
            (id, user_id, wave_id, registration_number, full_name, status, gender, birth_place, \
             birth_date, nik, religion_id, street, rt, rw, province_code, regency_code, \
             district_code, village_code, province, city, district, village, \
             student_residence_id, travel_distance_id, travel_time_id, transportation_id, \
             financing_source_id, previous_school_name, graduation_year) \
         VALUES ($1,$2,$3,'SUB-0001','Siswa Uji','DRAFT','MALE','Bandung',$4,'3204101204130001',$5,\
                 'Jl. Uji','01','02','32','32.04','32.04.10','32.04.10.2001','JAWA BARAT',\
                 'KAB. BANDUNG','SOREANG','PARUNGSERAB',$5,$5,$5,$5,$5,'MI Uji',2026)",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(wave_id)
    .bind(jiff_sqlx::Date::from(bdate))
    .bind(opt_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_application_parents \
            (application_id, relation, name, nik, birth_place, birth_date, occupation_id, phone, life_status_id, is_primary, same_address_as_student) \
         VALUES ($1,'FATHER','Budi','3204101204800001','Bandung',$4,$3,'081234567891',$2,true,true), \
                ($1,'MOTHER','Siti','3204101204820002','Bandung',$4,$3,'081234567892',$2,false,true)",
    )
    .bind(app_id)
    .bind(alive_id)
    .bind(opt_id)
    .bind(jiff_sqlx::Date::from(bdate))
    .execute(pool)
    .await?;
    seed_required_docs(pool, app_id).await?;
    Ok(app_id)
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_clears_nullable_fields_with_null_and_preserves_omitted_fields(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    let opt_id = Uuid::new_v4();
    let alive_id = Uuid::new_v4();
    let _wave_id = seed_open_wave(&pool, ay_id, "CLR1", 10, 150_000).await?;
    mount_patch_mocks(&upstream, ay_id, opt_id, alive_id).await;
    let h = build_harness(pool.clone(), &upstream.uri(), None, 20);

    let (s_ens, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/ensure",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_ens, StatusCode::CREATED);

    let (s_seed, _) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({
            "fullName": "Ahmad Siswa",
            "nickname": "Ahm",
            "gender": "MALE",
            "birthPlace": "Bandung",
            "nik": "3204101204130001",
            "disabilityTypeId": opt_id,
            "street": "Jl. Awal",
            "provinceCode": "32",
            "regencyCode": "32.04",
            "districtCode": "32.04.10",
            "villageCode": "32.04.10.2001",
            "parents": [
                { "relation": "FATHER", "name": "Budi", "sameAddressAsStudent": true, "isPrimary": true },
                { "relation": "MOTHER", "name": "Siti", "sameAddressAsStudent": false, "street": "Jl. Ibu" }
            ]
        })),
    )
    .await?;
    assert_eq!(s_seed, StatusCode::OK);

    let (s_clear, cleared) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({
            "nickname": null,
            "disabilityTypeId": null,
            "street": null
        })),
    )
    .await?;
    assert_eq!(s_clear, StatusCode::OK);
    let cdata = &cleared["data"];
    assert_eq!(cdata["nickname"], Value::Null);
    assert_eq!(cdata["disabilityTypeId"], Value::Null);
    assert_eq!(cdata["street"], Value::Null);
    assert_eq!(cdata["fullName"], "Ahmad Siswa");
    assert_eq!(cdata["birthPlace"], "Bandung");
    assert_eq!(cdata["nik"], "3204101204130001");
    assert_eq!(cdata["gender"], "MALE");
    assert_eq!(cdata["province"], "JAWA BARAT");
    assert_eq!(cdata["parents"][0]["street"], Value::Null);
    assert_eq!(cdata["parents"][1]["street"], "Jl. Ibu");

    let (s_reg_clear, reg_cleared) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/my-application",
        Some("applicant-token"),
        Some(json!({ "provinceCode": null })),
    )
    .await?;
    assert_eq!(s_reg_clear, StatusCode::OK);
    let rdata = &reg_cleared["data"];
    assert_eq!(rdata["province"], Value::Null);
    assert_eq!(rdata["provinceCode"], Value::Null);
    assert_eq!(rdata["village"], Value::Null);
    assert_eq!(rdata["parents"][0]["province"], Value::Null);
    assert_eq!(rdata["parents"][0]["provinceCode"], Value::Null);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_allows_inactive_or_future_unexpired_wave_and_rejects_expired_wave(
    pool: PgPool,
) -> TestResult {
    let upstream = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    let opt_id = Uuid::new_v4();
    let alive_id = Uuid::new_v4();
    mount_patch_mocks(&upstream, ay_id, opt_id, alive_id).await;
    let h = build_harness(pool.clone(), &upstream.uri(), None, 20);

    let today = admission_service::shared::time::admission_today(&jakarta_tz());
    let wave_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, is_active) \
         VALUES ($1, 'Gelombang Off', 'SUB', $2, $3, $4, 10, 100000, false)",
    )
    .bind(wave_id)
    .bind(ay_id)
    .bind(jiff_sqlx::Date::from(today.saturating_sub(jiff::Span::new().days(5))))
    .bind(jiff_sqlx::Date::from(today.saturating_add(jiff::Span::new().days(5))))
    .execute(&pool)
    .await?;

    let app_id = seed_complete_draft(&pool, h.applicant_id, wave_id, opt_id, alive_id).await?;

    let (s_inactive, sub_inactive) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/submit",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_inactive, StatusCode::CREATED);
    assert_eq!(sub_inactive["data"]["status"], "SUBMITTED");

    sqlx::query("UPDATE admission_applications SET status = 'DRAFT' WHERE id = $1")
        .bind(app_id)
        .execute(&pool)
        .await?;
    sqlx::query(
        "UPDATE admission_waves SET start_date = $2, end_date = $3, is_active = true WHERE id = $1",
    )
    .bind(wave_id)
    .bind(jiff_sqlx::Date::from(
        today.saturating_add(jiff::Span::new().days(3)),
    ))
    .bind(jiff_sqlx::Date::from(
        today.saturating_add(jiff::Span::new().days(20)),
    ))
    .execute(&pool)
    .await?;

    let (s_future, sub_future) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/submit",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_future, StatusCode::CREATED);
    assert_eq!(sub_future["data"]["status"], "SUBMITTED");

    sqlx::query("UPDATE admission_applications SET status = 'DRAFT' WHERE id = $1")
        .bind(app_id)
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE admission_waves SET start_date = $2, end_date = $3 WHERE id = $1")
        .bind(wave_id)
        .bind(jiff_sqlx::Date::from(
            today.saturating_sub(jiff::Span::new().days(10)),
        ))
        .bind(jiff_sqlx::Date::from(
            today.saturating_sub(jiff::Span::new().days(1)),
        ))
        .execute(&pool)
        .await?;

    let (s_expired, expired_body) = send_json(
        &h.router,
        Method::POST,
        "/admissions/my-application/submit",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s_expired, StatusCode::CONFLICT);
    assert_eq!(expired_body["code"], "WAVE_CLOSED");
    Ok(())
}

#[test]
fn openapi_registers_all_10_applicant_paths() -> TestResult {
    let doc = build_openapi_document();
    let expected = [
        ("/admissions/grades", "get"),
        ("/admissions/register", "post"),
        ("/admissions/form-options", "get"),
        ("/admissions/my-application", "get"),
        ("/admissions/my-application", "patch"),
        ("/admissions/my-application/ensure", "post"),
        ("/admissions/my-application/submit", "post"),
        ("/admissions/my-application/documents/{typeCode}", "put"),
        ("/admissions/my-application/attachments", "post"),
        ("/admissions/my-application/payment", "put"),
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
