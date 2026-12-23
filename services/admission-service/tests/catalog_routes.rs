use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::openapi::build_openapi_document;
use admission_service::platform::account_provisioning::{
    AccountLookupResult, AccountProvisioningPort, AccountSummary, ProvisionAccountInput,
    ProvisionedAccount,
};
use admission_service::platform::option_lists::{OptionListKey, OptionRef};
use admission_service::platform::reference_lookup::{
    AcademicTimeline, GradeRef, HttpReferenceLookup, NamedRef, ReferenceLookupPort,
};
use admission_service::platform::region_lookup::{RegionLookupPort, RegionRef};
use admission_service::platform::student_enrollment::{
    EnrollStudentPayload, EnrollStudentResult, StudentEnrollmentPort,
};
use admission_service::shared::rate_limit::RegisterRateLimiter;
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
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ADMIN_PERMISSIONS: [&str; 17] = [
    "admissions.read",
    "admission-waves.read",
    "admission-waves.create",
    "admission-waves.update",
    "admission-waves.delete",
    "admission-bank-accounts.read",
    "admission-bank-accounts.create",
    "admission-bank-accounts.update",
    "admission-bank-accounts.delete",
    "admission-document-types.read",
    "admission-document-types.create",
    "admission-document-types.update",
    "admission-document-types.delete",
    "admission-announcements.read",
    "admission-announcements.create",
    "admission-announcements.update",
    "admission-announcements.delete",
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
    fn snapshot(&self) -> Result<Vec<AuditLogEntry>, Box<dyn std::error::Error>> {
        let guard = self.entries.lock().map_err(|_| "audit lock poisoned")?;
        Ok(guard.clone())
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

struct StubPlatform;

#[async_trait]
impl AccountProvisioningPort for StubPlatform {
    async fn provision(&self, _: &ProvisionAccountInput) -> Result<ProvisionedAccount, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
    async fn deprovision(&self, _: Uuid) -> Result<(), AppError> {
        Ok(())
    }
    async fn lookup(&self, _: &str) -> Result<AccountLookupResult, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
    async fn find_summary(&self, _: Uuid) -> Result<Option<AccountSummary>, AppError> {
        Ok(None)
    }
}

#[async_trait]
impl ReferenceLookupPort for StubPlatform {
    async fn list_academic_years(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn first_semester_of(&self, _: Uuid) -> Result<Option<AcademicTimeline>, AppError> {
        Ok(None)
    }
    async fn list_occupations(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn list_educations(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn list_religions(&self, _: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }
    async fn active_religions(&self) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }
    async fn active_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }
    async fn list_grades(&self, _: &[Uuid]) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }
    async fn active_options(&self, _: OptionListKey) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }
    async fn options_by_ids(
        &self,
        _: OptionListKey,
        _: &[Uuid],
    ) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl RegionLookupPort for StubPlatform {
    async fn by_codes(&self, _: &[String]) -> Result<Vec<RegionRef>, AppError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl StudentEnrollmentPort for StubPlatform {
    async fn enroll(
        &self,
        _: &EnrollStudentPayload,
        _: &str,
    ) -> Result<EnrollStudentResult, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
    async fn update_nis(&self, _: Uuid, _: &str, _: &str) -> Result<(), AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
}

struct TestHarness {
    router: Router,
    audit: Arc<RecordingAudit>,
    admin_id: Uuid,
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

fn build_tokens(admin_id: Uuid, app_id: Uuid, other_id: Uuid) -> HashMap<String, Identity> {
    let mut tokens = HashMap::new();
    tokens.insert(
        "admin-token".to_owned(),
        identity(admin_id, "admin@mts241.sch.id", ADMIN_PERMISSIONS.to_vec()),
    );
    tokens.insert(
        "applicant-token".to_owned(),
        identity(app_id, "calon1@test.id", vec!["admissions.apply"]),
    );
    tokens.insert(
        "other-applicant-token".to_owned(),
        identity(other_id, "calon2@test.id", vec!["admissions.apply"]),
    );
    tokens.insert(
        "plain-auth-token".to_owned(),
        identity(Uuid::new_v4(), "plain@test.id", vec![]),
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

fn build_harness(pool: PgPool, academic_uri: Option<&str>, s3_uri: Option<&str>) -> TestHarness {
    let (admin_id, applicant_id, other_applicant_id) =
        (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let audit = Arc::new(RecordingAudit::default());
    let platform = Arc::new(StubPlatform);
    let reference_lookup: Arc<dyn ReferenceLookupPort> = match academic_uri {
        Some(uri) => Arc::new(HttpReferenceLookup::new(
            ServiceClient::new(
                reqwest::Client::new(),
                "prov-secret".to_owned(),
                Duration::from_secs(2),
            ),
            uri,
            uri,
        )),
        None => Arc::clone(&platform) as Arc<dyn ReferenceLookupPort>,
    };
    let state = AdmissionState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        provisioning_token: "prov-secret".to_owned(),
        identity: Arc::new(StubIdentity {
            tokens: build_tokens(admin_id, applicant_id, other_applicant_id),
        }),
        audit_log: Arc::clone(&audit) as Arc<dyn AuditLogClient>,
        storage: make_storage(s3_uri.unwrap_or("http://127.0.0.1:9")),
        account_provisioning: Arc::clone(&platform) as Arc<dyn AccountProvisioningPort>,
        reference_lookup,
        region_lookup: Arc::clone(&platform) as Arc<dyn RegionLookupPort>,
        student_enrollment: platform,
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), 20, 0),
    };
    TestHarness {
        router: build_router(state),
        audit,
        admin_id,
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
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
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
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?.to_vec();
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

async fn seed_wave(
    pool: &PgPool,
    code: &str,
    quota: i32,
    fee: i64,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let ay_id = Uuid::new_v4();
    let wave_id = Uuid::new_v4();
    let start = jiff::civil::date(2020, 1, 1);
    let end = jiff::civil::date(2035, 12, 31);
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
    Ok((wave_id, ay_id))
}

async fn seed_application(
    pool: &PgPool,
    user_id: Uuid,
    wave_id: Uuid,
    reg_num: &str,
    status: &str,
    payment_status: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let app_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
         VALUES ($1, $2, $3, $4, 'Calon Santri', $5)",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(wave_id)
    .bind(reg_num)
    .bind(status)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, 250000, $2)",
    )
    .bind(app_id)
    .bind(payment_status)
    .execute(pool)
    .await?;
    Ok(app_id)
}

async fn insert_file(pool: &PgPool, id: Uuid, app_id: Option<Uuid>, key: &str) -> TestResult {
    sqlx::query(
        "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
         VALUES ($1, $2, 'kk.pdf', 'Kartu \"Keluarga\".pdf', 'application/pdf', 13, $3)",
    )
    .bind(id)
    .bind(app_id)
    .bind(key)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn files_endpoint_enforces_auth_and_rejects_unlinked(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone(), None, None);
    let (wave_id, _) = seed_wave(&pool, "FIL0", 10, 100_000).await?;
    let app_id = seed_application(
        &pool,
        h.applicant_id,
        wave_id,
        "FIL0-0001",
        "DRAFT",
        "UNPAID",
    )
    .await?;
    let (linked, orphan) = (Uuid::new_v4(), Uuid::new_v4());
    insert_file(&pool, linked, Some(app_id), "admission/documents/a.pdf").await?;
    insert_file(&pool, orphan, None, "admission/documents/b.pdf").await?;

    let (unauth, _, _) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/files/{linked}"),
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forbid, _, _) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/files/{linked}"),
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);
    let (missing, _, _) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/files/{orphan}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(missing, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn files_endpoint_streams_with_security_headers(pool: PgPool) -> TestResult {
    let s3 = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/admission-test/admission/documents/kk.pdf"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/pdf")
                .set_body_bytes(b"%PDF-1.7\nbody".to_vec()),
        )
        .mount(&s3)
        .await;
    let h = build_harness(pool.clone(), None, Some(&s3.uri()));
    let (wave_id, _) = seed_wave(&pool, "FIL1", 10, 100_000).await?;
    let app_id = seed_application(
        &pool,
        h.applicant_id,
        wave_id,
        "FIL1-0001",
        "DRAFT",
        "UNPAID",
    )
    .await?;
    let fid = Uuid::new_v4();
    insert_file(&pool, fid, Some(app_id), "admission/documents/kk.pdf").await?;

    let (ok, hdr, body) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/files/{fid}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(ok, StatusCode::OK);
    assert_eq!(body, b"%PDF-1.7\nbody");
    assert_eq!(
        hdr.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    assert_eq!(
        hdr.get(header::CACHE_CONTROL).and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    assert_eq!(
        hdr.get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert!(
        hdr.get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .starts_with("inline; ")
    );

    let (dl_ok, dl_hdr, _) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/files/{fid}?download=1"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(dl_ok, StatusCode::OK);
    assert!(
        dl_hdr
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .starts_with("attachment; ")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn notifications_endpoints_list_mark_one_and_read_all(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone(), None, None);
    let (s0, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/my-application/notifications",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(s0, StatusCode::NOT_FOUND);
    let (wave_id, _) = seed_wave(&pool, "NTF1", 10, 100_000).await?;
    let app_id = seed_application(
        &pool,
        h.applicant_id,
        wave_id,
        "NTF1-0001",
        "DRAFT",
        "UNPAID",
    )
    .await?;
    let other_app = seed_application(
        &pool,
        h.other_applicant_id,
        wave_id,
        "NTF1-0002",
        "DRAFT",
        "UNPAID",
    )
    .await?;
    let (n1, n2, other_n) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    for (nid, target, title) in [
        (n1, app_id, "Satu"),
        (n2, app_id, "Dua"),
        (other_n, other_app, "Lain"),
    ] {
        sqlx::query("INSERT INTO admission_notifications (id, application_id, type, title, message) VALUES ($1, $2, 'GENERAL', $3, 'Pesan')")
            .bind(nid).bind(target).bind(title).execute(&pool).await?;
    }
    let (forbid, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/my-application/notifications",
        Some("plain-auth-token"),
        None,
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);
    let (ok, list_json) = send_json(
        &h.router,
        Method::GET,
        "/admissions/my-application/notifications",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(ok, StatusCode::OK);
    assert_eq!(list_json["meta"]["unreadCount"], json!(2));
    let (other_s, _) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/notifications/{other_n}/read"),
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(other_s, StatusCode::NOT_FOUND);
    let (one_s, one_j) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/notifications/{n1}/read"),
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(one_s, StatusCode::OK);
    assert!(one_j["data"]["readAt"].is_string());
    let (all_s, all_j) = send_json(
        &h.router,
        Method::PATCH,
        "/admissions/notifications/read-all",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(all_s, StatusCode::OK);
    assert_eq!(all_j["data"], json!({ "success": true, "updatedCount": 1 }));
    Ok(())
}

async fn mock_academic_year(ay_id: Uuid) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200, "message": "Success", "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(&server)
        .await;
    server
}

#[sqlx::test(migrations = "./migrations")]
async fn waves_create_validation_and_public_active_endpoint(pool: PgPool) -> TestResult {
    let ay_id = Uuid::new_v4();
    let academic = mock_academic_year(ay_id).await;
    let h = build_harness(pool.clone(), Some(&academic.uri()), None);

    let wave_body = json!({
        "name": "Gelombang 1", "code": "GEL-1", "academicYearId": ay_id,
        "startDate": "2020-01-01", "endDate": "2035-12-31", "quota": 20, "registrationFee": 250_000
    });
    let (s_ok, created) = send_json(
        &h.router,
        Method::POST,
        "/admissions/waves",
        Some("admin-token"),
        Some(wave_body.clone()),
    )
    .await?;
    assert_eq!(s_ok, StatusCode::CREATED);
    assert_eq!(created["data"]["registrationFee"], json!(250_000));
    assert_eq!(created["data"]["academicYear"]["name"], json!("2026/2027"));
    let (s_dup, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/waves",
        Some("admin-token"),
        Some(wave_body),
    )
    .await?;
    assert_eq!(s_dup, StatusCode::CONFLICT);
    let bad_dates = json!({ "name": "Bad", "code": "GEL-B", "academicYearId": ay_id, "startDate": "2026-07-10", "endDate": "2026-07-10", "quota": 10, "registrationFee": 0 });
    let (s_bad, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/waves",
        Some("admin-token"),
        Some(bad_dates),
    )
    .await?;
    assert_eq!(s_bad, StatusCode::BAD_REQUEST);

    let wave_id = Uuid::parse_str(created["data"]["id"].as_str().ok_or("id")?)?;
    seed_application(
        &pool,
        h.applicant_id,
        wave_id,
        "GEL-1-0001",
        "SUBMITTED",
        "VERIFIED",
    )
    .await?;
    let (pub_s, pub_j) = send_json(
        &h.router,
        Method::GET,
        "/admissions/waves/active",
        None,
        None,
    )
    .await?;
    assert_eq!(pub_s, StatusCode::OK);
    assert_eq!(pub_j["data"]["waves"][0]["remainingQuota"], json!(19));
    assert_eq!(
        pub_j["data"]["waves"][0]["academicYear"],
        json!("2026/2027")
    );
    assert_eq!(
        pub_j["data"]["documentTypes"].as_array().map(Vec::len),
        Some(7)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn waves_list_patch_delete_and_audit(pool: PgPool) -> TestResult {
    let ay_id = Uuid::new_v4();
    let academic = mock_academic_year(ay_id).await;
    let h = build_harness(pool.clone(), Some(&academic.uri()), None);
    let w1_body = json!({ "name": "G1", "code": "GW1", "academicYearId": ay_id, "startDate": "2026-01-01", "endDate": "2026-06-30", "quota": 10, "registrationFee": 100_000 });
    let (_, w1) = send_json(
        &h.router,
        Method::POST,
        "/admissions/waves",
        Some("admin-token"),
        Some(w1_body),
    )
    .await?;
    let w1_id = Uuid::parse_str(w1["data"]["id"].as_str().ok_or("id")?)?;
    seed_application(
        &pool,
        h.applicant_id,
        w1_id,
        "GW1-0001",
        "SUBMITTED",
        "VERIFIED",
    )
    .await?;

    let (list_s, list_j) = send_json(
        &h.router,
        Method::GET,
        "/admissions/waves?page=1&limit=10&isActive=true&search=GW1",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(list_s, StatusCode::OK);
    assert_eq!(list_j["data"][0]["filledCount"], json!(1));
    assert_eq!(list_j["meta"]["totalPages"], json!(1));
    let (get_s, get_j) = send_json(
        &h.router,
        Method::GET,
        &format!("/admissions/waves/{w1_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(get_s, StatusCode::OK);
    assert_eq!(get_j["data"]["_count"]["applications"], json!(1));

    let (patch_s, patched) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/waves/{w1_id}"),
        Some("admin-token"),
        Some(json!({ "quota": 25, "registrationFee": 300_000 })),
    )
    .await?;
    assert_eq!(patch_s, StatusCode::OK);
    assert_eq!(patched["data"]["registrationFee"], json!(300_000));
    let (del_conf, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/waves/{w1_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(del_conf, StatusCode::CONFLICT);

    let w2_body = json!({ "name": "G2", "code": "GW2", "academicYearId": ay_id, "startDate": "2027-01-01", "endDate": "2027-06-30", "quota": 15, "registrationFee": 0 });
    let (_, w2) = send_json(
        &h.router,
        Method::POST,
        "/admissions/waves",
        Some("admin-token"),
        Some(w2_body),
    )
    .await?;
    let w2_id = w2["data"]["id"].as_str().ok_or("w2")?;
    let (del_ok, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/waves/{w2_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(del_ok, StatusCode::NO_CONTENT);
    let audits = h.audit.snapshot()?;
    assert!(audits.iter().any(|a| a.action == "admission.wave.delete"
        && a.user_id.as_deref() == Some(&h.admin_id.to_string())));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bank_accounts_crud_enforces_validation_permissions_and_soft_delete(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool, None, None);
    let (forbid, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/bank-accounts",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);
    let (bad, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/bank-accounts",
        Some("admin-token"),
        Some(json!({ "bankName": "BSI", "accountNumber": "123", "accountHolder": "MTs" })),
    )
    .await?;
    assert_eq!(bad, StatusCode::BAD_REQUEST);

    let (c_s, created) = send_json(&h.router, Method::POST, "/admissions/bank-accounts", Some("admin-token"), Some(json!({ "bankName": "BSI", "accountNumber": "7123456789", "accountHolder": "MTs 241", "sortOrder": 1 }))).await?;
    assert_eq!(c_s, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().ok_or("id")?;
    let (l_s, list) = send_json(
        &h.router,
        Method::GET,
        "/admissions/bank-accounts",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(l_s, StatusCode::OK);
    assert_eq!(list["data"].as_array().map(Vec::len), Some(1));
    let (p_s, patched) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/bank-accounts/{id}"),
        Some("admin-token"),
        Some(json!({ "bankName": "BSI Pusat", "isActive": false })),
    )
    .await?;
    assert_eq!(p_s, StatusCode::OK);
    assert_eq!(patched["data"]["bankName"], json!("BSI Pusat"));
    let (d_s, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/bank-accounts/{id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(d_s, StatusCode::NO_CONTENT);
    let (d2_s, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/bank-accounts/{id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(d2_s, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn document_types_create_validation_and_reorder(pool: PgPool) -> TestResult {
    let h = build_harness(pool, None, None);
    let (l_s, initial) = send_json(
        &h.router,
        Method::GET,
        "/admissions/document-types",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(l_s, StatusCode::OK);
    let types = initial["data"].as_array().ok_or("types")?;
    assert_eq!(types.len(), 7);

    let (bad_later, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/document-types",
        Some("admin-token"),
        Some(json!({ "name": "Surat Sehat", "requirement": "LATER", "isActive": true })),
    )
    .await?;
    assert_eq!(bad_later, StatusCode::BAD_REQUEST);
    let (c_s, created) = send_json(
        &h.router,
        Method::POST,
        "/admissions/document-types",
        Some("admin-token"),
        Some(json!({ "name": "Surat Sehat", "requirement": "REQUIRED", "isActive": true })),
    )
    .await?;
    assert_eq!(c_s, StatusCode::CREATED);
    assert_eq!(created["data"]["code"], json!("SURAT_SEHAT"));
    let created_id = created["data"]["id"].as_str().ok_or("id")?;
    let (dup, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/document-types",
        Some("admin-token"),
        Some(json!({ "name": "surat sehat", "requirement": "OPTIONAL", "isActive": true })),
    )
    .await?;
    assert_eq!(dup, StatusCode::CONFLICT);
    let (bad_ord, _) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/document-types/order",
        Some("admin-token"),
        Some(json!({ "ids": [created_id] })),
    )
    .await?;
    assert_eq!(bad_ord, StatusCode::BAD_REQUEST);

    let mut all_ids: Vec<String> = types
        .iter()
        .filter_map(|t| t["id"].as_str().map(str::to_owned))
        .collect();
    all_ids.insert(0, created_id.to_owned());
    let (ord_s, ordered) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/document-types/order",
        Some("admin-token"),
        Some(json!({ "ids": all_ids })),
    )
    .await?;
    assert_eq!(ord_s, StatusCode::OK);
    assert_eq!(ordered["data"][0]["sortOrder"], json!(1));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn document_types_downgrade_triggers_verify_and_blocks_used_delete(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone(), None, None);
    let (_, initial) = send_json(
        &h.router,
        Method::GET,
        "/admissions/document-types",
        Some("admin-token"),
        None,
    )
    .await?;
    let types = initial["data"].as_array().ok_or("types")?;
    let (_, created) = send_json(
        &h.router,
        Method::POST,
        "/admissions/document-types",
        Some("admin-token"),
        Some(json!({ "name": "Surat Sehat", "requirement": "REQUIRED", "isActive": true })),
    )
    .await?;
    let created_id = created["data"]["id"].as_str().ok_or("id")?;

    let (wave_id, _) = seed_wave(&pool, "DT1", 10, 100_000).await?;
    let app_id = seed_application(
        &pool,
        h.applicant_id,
        wave_id,
        "DT1-0001",
        "SUBMITTED",
        "VERIFIED",
    )
    .await?;
    let file_id = Uuid::new_v4();
    insert_file(&pool, file_id, Some(app_id), "admission/documents/d.pdf").await?;
    for row in types
        .iter()
        .filter(|r| r["requirement"] == json!("REQUIRED"))
    {
        let tid = Uuid::parse_str(row["id"].as_str().ok_or("tid")?)?;
        sqlx::query("INSERT INTO admission_documents (application_id, document_type_id, file_id, status) VALUES ($1, $2, $3, 'APPROVED')")
            .bind(app_id).bind(tid).bind(file_id).execute(&pool).await?;
    }

    let (down_s, downgraded) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/document-types/{created_id}"),
        Some("admin-token"),
        Some(json!({ "requirement": "OPTIONAL", "lateDueMonths": null })),
    )
    .await?;
    assert_eq!(down_s, StatusCode::OK);
    assert_eq!(downgraded["data"]["isRequired"], json!(false));
    let app_status: String =
        sqlx::query_scalar("SELECT status FROM admission_applications WHERE id = $1")
            .bind(app_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(app_status, "VERIFIED");

    let (del_ok, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/document-types/{created_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(del_ok, StatusCode::NO_CONTENT);
    let used_id = types[0]["id"].as_str().ok_or("used")?;
    let (del_conf, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/document-types/{used_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(del_conf, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn announcements_publish_fan_out_and_user_visibility(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone(), None, None);
    let (wave1, _) = seed_wave(&pool, "ANN1", 10, 100_000).await?;
    let (wave2, _) = seed_wave(&pool, "ANN2", 10, 100_000).await?;
    let app1 =
        seed_application(&pool, h.applicant_id, wave1, "ANN1-0001", "DRAFT", "UNPAID").await?;
    let app2 = seed_application(
        &pool,
        h.other_applicant_id,
        wave2,
        "ANN2-0001",
        "DRAFT",
        "UNPAID",
    )
    .await?;

    let (unauth, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/announcements",
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (_, c1) = send_json(
        &h.router,
        Method::POST,
        "/admissions/manage-announcements",
        Some("admin-token"),
        Some(json!({ "title": "Info G1", "content": "G1", "waveId": wave1 })),
    )
    .await?;
    let (_, c2) = send_json(
        &h.router,
        Method::POST,
        "/admissions/manage-announcements",
        Some("admin-token"),
        Some(json!({ "title": "Info All", "content": "All" })),
    )
    .await?;
    let (ann1, ann2) = (
        c1["data"]["id"].as_str().ok_or("a1")?,
        c2["data"]["id"].as_str().ok_or("a2")?,
    );

    let (p1, pub1) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/manage-announcements/{ann1}/publish"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(p1, StatusCode::CREATED);
    assert_eq!(pub1["data"]["isPublished"], json!(true));
    let (p2, _) = send_json(
        &h.router,
        Method::POST,
        &format!("/admissions/manage-announcements/{ann2}/publish"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(p2, StatusCode::CREATED);

    let n1: i64 = sqlx::query_scalar("SELECT COUNT(*)::bigint FROM admission_notifications WHERE application_id = $1 AND type = 'ANNOUNCEMENT'").bind(app1).fetch_one(&pool).await?;
    let n2: i64 = sqlx::query_scalar("SELECT COUNT(*)::bigint FROM admission_notifications WHERE application_id = $1 AND type = 'ANNOUNCEMENT'").bind(app2).fetch_one(&pool).await?;
    assert_eq!((n1, n2), (2, 1));
    let (_, plain_list) = send_json(
        &h.router,
        Method::GET,
        "/admissions/announcements",
        Some("plain-auth-token"),
        None,
    )
    .await?;
    assert_eq!(plain_list["data"].as_array().map(Vec::len), Some(1));
    let (_, app_list) = send_json(
        &h.router,
        Method::GET,
        "/admissions/announcements",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(app_list["data"].as_array().map(Vec::len), Some(2));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn announcements_manage_list_patch_and_soft_delete(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone(), None, None);
    let (wave1, _) = seed_wave(&pool, "ANM1", 10, 100_000).await?;
    let (c_s, created) = send_json(
        &h.router,
        Method::POST,
        "/admissions/manage-announcements",
        Some("admin-token"),
        Some(json!({ "title": "Draft", "content": "Isi", "waveId": wave1, "isPublished": true })),
    )
    .await?;
    assert_eq!(c_s, StatusCode::CREATED);
    let ann_id = created["data"]["id"].as_str().ok_or("ann")?;

    let (p_s, patched) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/manage-announcements/{ann_id}"),
        Some("admin-token"),
        Some(json!({ "title": "Info Diubah", "waveId": null })),
    )
    .await?;
    assert_eq!(p_s, StatusCode::OK);
    assert_eq!(patched["data"]["title"], json!("Info Diubah"));
    assert_eq!(patched["data"]["waveId"], Value::Null);

    let (m_s, manage) = send_json(
        &h.router,
        Method::GET,
        "/admissions/manage-announcements?page=1&limit=10&isPublished=true",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(m_s, StatusCode::OK);
    assert_eq!(manage["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(manage["meta"]["totalPages"], json!(1));

    let (d_s, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/manage-announcements/{ann_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(d_s, StatusCode::NO_CONTENT);
    let (_, after) = send_json(
        &h.router,
        Method::GET,
        "/admissions/manage-announcements",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(after["data"].as_array().map(Vec::len), Some(0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn waves_create_and_update_abort_cleanly_when_academic_service_fails(
    pool: PgPool,
) -> TestResult {
    let ay_id = Uuid::new_v4();
    let academic = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&academic)
        .await;
    let h = build_harness(pool.clone(), Some(&academic.uri()), None);

    let body = json!({
        "name": "Gel Fail", "code": "GFAIL", "academicYearId": ay_id,
        "startDate": "2026-01-01", "endDate": "2026-12-31", "quota": 10, "registrationFee": 100_000
    });
    let (create_s, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/waves",
        Some("admin-token"),
        Some(body),
    )
    .await?;
    assert_eq!(create_s, StatusCode::SERVICE_UNAVAILABLE);
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*)::bigint FROM admission_waves")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count, 0);

    let (wave_id, _) = seed_wave(&pool, "GSAFE", 10, 100_000).await?;
    let (patch_s, _) = send_json(
        &h.router,
        Method::PATCH,
        &format!("/admissions/waves/{wave_id}"),
        Some("admin-token"),
        Some(json!({ "name": "Mutated", "quota": 99 })),
    )
    .await?;
    assert_eq!(patch_s, StatusCode::SERVICE_UNAVAILABLE);
    let (name, quota): (String, i32) =
        sqlx::query_as("SELECT name, quota FROM admission_waves WHERE id = $1")
            .bind(wave_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!((name.as_str(), quota), ("Gelombang GSAFE", 10));
    assert_eq!(h.audit.snapshot()?.len(), 0);
    Ok(())
}

#[test]
fn openapi_document_includes_all_25_catalog_and_shared_operations() -> TestResult {
    let doc = build_openapi_document();
    let json_val = serde_json::to_value(doc)?;
    let paths = json_val["paths"].as_object().ok_or("paths")?;
    let expected = [
        "/admissions/files/{fileId}",
        "/admissions/my-application/notifications",
        "/admissions/notifications/read-all",
        "/admissions/notifications/{id}/read",
        "/admissions/waves/active",
        "/admissions/waves",
        "/admissions/waves/{id}",
        "/admissions/bank-accounts",
        "/admissions/bank-accounts/{id}",
        "/admissions/document-types",
        "/admissions/document-types/order",
        "/admissions/document-types/{id}",
        "/admissions/announcements",
        "/admissions/manage-announcements",
        "/admissions/manage-announcements/{id}",
        "/admissions/manage-announcements/{id}/publish",
    ];
    for p in expected {
        assert!(paths.contains_key(p), "missing OpenAPI path {p}");
    }
    Ok(())
}
