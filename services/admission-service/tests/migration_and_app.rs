use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::platform::account_provisioning::{
    AccountLookupResult, AccountProvisioningPort, AccountSummary, ProvisionAccountInput,
    ProvisionedAccount,
};
use admission_service::platform::option_lists::{OptionListKey, OptionRef};
use admission_service::platform::reference_lookup::{
    AcademicTimeline, GradeRef, NamedRef, ReferenceLookupPort,
};
use admission_service::platform::region_lookup::{RegionLookupPort, RegionRef};
use admission_service::platform::student_enrollment::{
    EnrollStudentPayload, EnrollStudentResult, StudentEnrollmentPort,
};
use admission_service::shared::audit::record_audit;
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::shared::response::QueueResponse;
use admission_service::shared::upload::extract_multipart_file;
use admission_service::state::AdmissionState;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Multipart;
use axum::http::{Method, Request, StatusCode, header};
use axum::routing::post;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::auth::{AuthenticatedUser, HasIdentityPort};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::password::PasswordHasher;
use platform_core::provisioning::{HasProvisioningToken, PROVISIONING_HEADER, ProvisioningToken};
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 16] = [
    "admission_achievements",
    "admission_announcements",
    "admission_application_parents",
    "admission_applications",
    "admission_bank_accounts",
    "admission_document_types",
    "admission_documents",
    "admission_downloads",
    "admission_landing_images",
    "admission_landing_sections",
    "admission_nis_locks",
    "admission_notifications",
    "admission_payments",
    "admission_scholarships",
    "admission_waves",
    "files",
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
    fail: bool,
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
            if self.fail {
                return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
            }
            let mut guard = self
                .entries
                .lock()
                .map_err(|_| AppError::internal("audit mutex poisoned"))?;
            guard.push(entry);
            Ok(())
        })
    }
}

struct StubStorage;

impl ObjectStoragePort for StubStorage {
    fn put<'life0, 'life1, 'life2, 'async_trait>(
        &'life0 self,
        _key: &'life1 str,
        _bytes: Vec<u8>,
        _content_type: &'life2 str,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), AppError>> + Send + 'async_trait>,
    >
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        'life2: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async { Ok(()) })
    }

    fn get<'life0, 'life1, 'async_trait>(
        &'life0 self,
        _key: &'life1 str,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<StoredObject, AppError>> + Send + 'async_trait>,
    >
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async { Err(AppError::not_found("FILE_NOT_FOUND")) })
    }

    fn delete<'life0, 'life1, 'async_trait>(
        &'life0 self,
        _key: &'life1 str,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), AppError>> + Send + 'async_trait>,
    >
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async { Ok(()) })
    }
}

struct StubPlatform;

#[async_trait]
impl AccountProvisioningPort for StubPlatform {
    async fn provision(
        &self,
        _input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn deprovision(&self, _user_id: Uuid) -> Result<(), AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn lookup(&self, _username: &str) -> Result<AccountLookupResult, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn find_summary(&self, _user_id: Uuid) -> Result<Option<AccountSummary>, AppError> {
        Ok(None)
    }
}

#[async_trait]
impl ReferenceLookupPort for StubPlatform {
    async fn list_academic_years(&self, _ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }

    async fn first_semester_of(
        &self,
        _academic_year_id: Uuid,
    ) -> Result<Option<AcademicTimeline>, AppError> {
        Ok(None)
    }

    async fn list_occupations(&self, _ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_educations(&self, _ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_religions(&self, _ids: &[Uuid]) -> Result<Vec<NamedRef>, AppError> {
        Ok(Vec::new())
    }

    async fn active_religions(&self) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }

    async fn active_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_grades(&self, _ids: &[Uuid]) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }

    async fn active_options(&self, _key: OptionListKey) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }

    async fn options_by_ids(
        &self,
        _key: OptionListKey,
        _ids: &[Uuid],
    ) -> Result<Vec<OptionRef>, AppError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl RegionLookupPort for StubPlatform {
    async fn by_codes(&self, _codes: &[String]) -> Result<Vec<RegionRef>, AppError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl StudentEnrollmentPort for StubPlatform {
    async fn enroll(
        &self,
        _input: &EnrollStudentPayload,
        _bearer: &str,
    ) -> Result<EnrollStudentResult, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn update_nis(
        &self,
        _student_id: Uuid,
        _nis: &str,
        _bearer: &str,
    ) -> Result<(), AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
}

fn build_test_state(pool: PgPool) -> AdmissionState {
    let mut tokens = HashMap::new();
    tokens.insert(
        "valid-token".to_owned(),
        Identity {
            user_id: Uuid::new_v4().to_string(),
            username: "admin@mts241.sch.id".to_owned(),
            session_id: Uuid::new_v4().to_string(),
            roles: Vec::new(),
            permissions: vec!["admissions.read".to_owned()],
        },
    );
    let platform = Arc::new(StubPlatform);
    AdmissionState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        provisioning_token: "prov-secret".to_owned(),
        identity: Arc::new(StubIdentity { tokens }),
        audit_log: Arc::new(RecordingAudit::default()),
        storage: Arc::new(StubStorage),
        account_provisioning: Arc::clone(&platform) as Arc<dyn AccountProvisioningPort>,
        reference_lookup: Arc::clone(&platform) as Arc<dyn ReferenceLookupPort>,
        region_lookup: Arc::clone(&platform) as Arc<dyn RegionLookupPort>,
        student_enrollment: platform,
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), 20, 0),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn migration_creates_all_16_tables_and_7_document_types(pool: PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_type = 'BASE TABLE' \
         AND table_name <> '_sqlx_migrations' \
         ORDER BY table_name ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(tables, EXPECTED_TABLES);

    let doc_types: Vec<(String, bool, String)> = sqlx::query_as(
        "SELECT code, is_required, requirement \
         FROM admission_document_types ORDER BY sort_order ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        doc_types,
        vec![
            ("FAMILY_CARD".to_owned(), true, "REQUIRED".to_owned()),
            ("BIRTH_CERTIFICATE".to_owned(), true, "REQUIRED".to_owned()),
            ("PHOTO".to_owned(), true, "REQUIRED".to_owned()),
            (
                "GRADUATION_CERTIFICATE".to_owned(),
                false,
                "OPTIONAL".to_owned()
            ),
            ("REPORT_CARD".to_owned(), false, "OPTIONAL".to_owned()),
            ("SOCIAL_AID_CARD".to_owned(), false, "OPTIONAL".to_owned()),
            ("PARENT_ID_CARD".to_owned(), false, "OPTIONAL".to_owned()),
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn check_constraints_enforce_wave_doc_type_and_money_invariants(pool: PgPool) -> TestResult {
    let ay_id = Uuid::new_v4();
    let start = jiff::civil::date(2026, 7, 1);
    let end = jiff::civil::date(2026, 7, 31);

    let neg_fee = sqlx::query(
        "INSERT INTO admission_waves (name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
         VALUES ('Gel 1', 'G1', $1, $2, $3, 50, -1)",
    )
    .bind(ay_id)
    .bind(jiff_sqlx::Date::from(start))
    .bind(jiff_sqlx::Date::from(end))
    .execute(&pool)
    .await;
    assert!(neg_fee.is_err(), "negative registration_fee must fail");

    let bad_dates = sqlx::query(
        "INSERT INTO admission_waves (name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
         VALUES ('Gel 1', 'G2', $1, $2, $2, 50, 100000)",
    )
    .bind(ay_id)
    .bind(jiff_sqlx::Date::from(start))
    .execute(&pool)
    .await;
    assert!(bad_dates.is_err(), "end_date <= start_date must fail");

    let later_without_months = sqlx::query(
        "INSERT INTO admission_document_types (code, name, is_required, requirement, late_due_months, sort_order) \
         VALUES ('LATE_A', 'Dokumen Susulan', false, 'LATER', NULL, 8)",
    )
    .execute(&pool)
    .await;
    assert!(
        later_without_months.is_err(),
        "LATER without late_due_months must fail"
    );

    let required_with_months = sqlx::query(
        "INSERT INTO admission_document_types (code, name, is_required, requirement, late_due_months, sort_order) \
         VALUES ('REQ_A', 'Dokumen Wajib', true, 'REQUIRED', 3, 9)",
    )
    .execute(&pool)
    .await;
    assert!(
        required_with_months.is_err(),
        "REQUIRED with late_due_months must fail"
    );

    let later_valid = sqlx::query(
        "INSERT INTO admission_document_types (code, name, is_required, requirement, late_due_months, sort_order) \
         VALUES ('LATE_OK', 'SKHUN Asli', false, 'LATER', 3, 10)",
    )
    .execute(&pool)
    .await;
    assert!(
        later_valid.is_ok(),
        "valid LATER document type must succeed"
    );

    let wave_id = Uuid::new_v4();
    let app_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
         VALUES ($1, 'Gelombang 1', 'GEL1', $2, $3, $4, 100, 150000)",
    )
    .bind(wave_id)
    .bind(ay_id)
    .bind(jiff_sqlx::Date::from(start))
    .bind(jiff_sqlx::Date::from(end))
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name) \
         VALUES ($1, $2, $3, 'GEL1-0001', 'Ahmad')",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(wave_id)
    .execute(&pool)
    .await?;
    let neg_payment =
        sqlx::query("INSERT INTO admission_payments (application_id, amount) VALUES ($1, -500)")
            .bind(app_id)
            .execute(&pool)
            .await;
    assert!(neg_payment.is_err(), "negative payment amount must fail");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn health_endpoint_returns_200_and_standard_route_rejects_over_1_mib(
    pool: PgPool,
) -> TestResult {
    let state = build_test_state(pool);
    let router = build_router(state);

    let health_req = Request::builder().uri("/health").body(Body::empty())?;
    let health_resp = router.clone().oneshot(health_req).await?;
    assert_eq!(health_resp.status(), StatusCode::OK);
    assert!(health_resp.headers().contains_key("x-request-id"));

    let oversize = vec![b'a'; 1024 * 1024 + 1];
    let big_req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, oversize.len())
        .body(Body::from(oversize))?;
    let big_resp = router.oneshot(big_req).await?;
    assert_eq!(big_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

async fn check_auth(user: AuthenticatedUser) -> String {
    user.username
}

async fn check_prov(_token: ProvisioningToken) -> StatusCode {
    StatusCode::OK
}

async fn upload_echo(multipart: Multipart) -> Result<String, AppError> {
    let (name, bytes) = extract_multipart_file(multipart).await?;
    Ok(format!("{name}:{}", bytes.len()))
}

#[derive(Serialize)]
struct QueueMeta {
    total: i64,
}

#[sqlx::test(migrations = "./migrations")]
async fn state_implements_identity_and_provisioning_extractors(pool: PgPool) -> TestResult {
    let state = build_test_state(pool);
    let _id_port = state.identity_port();
    assert_eq!(state.provisioning_token(), "prov-secret");

    let app = Router::new()
        .route("/auth-check", axum::routing::get(check_auth))
        .route("/prov-check", axum::routing::get(check_prov))
        .with_state(state);

    let unauth_resp = app
        .clone()
        .oneshot(Request::builder().uri("/auth-check").body(Body::empty())?)
        .await?;
    assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

    let auth_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/auth-check")
                .header(header::AUTHORIZATION, "Bearer valid-token")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(auth_resp.status(), StatusCode::OK);

    let bad_prov = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/prov-check")
                .header(PROVISIONING_HEADER, "wrong")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(bad_prov.status(), StatusCode::UNAUTHORIZED);

    let good_prov = app
        .oneshot(
            Request::builder()
                .uri("/prov-check")
                .header(PROVISIONING_HEADER, "prov-secret")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(good_prov.status(), StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn multipart_extractor_reads_file_field() -> TestResult {
    let app = Router::new().route("/upload", post(upload_echo));
    let boundary = "----admission-boundary";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"kk.pdf\"\r\nContent-Type: application/pdf\r\n\r\n%PDF-1.7\r\n--{boundary}--\r\n"
    );
    let req = Request::builder()
        .method(Method::POST)
        .uri("/upload")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let txt = String::from_utf8(to_bytes(resp.into_body(), 1024).await?.to_vec())?;
    assert_eq!(txt, "kk.pdf:8");
    Ok(())
}

#[tokio::test]
async fn audit_helper_records_and_swallows_upstream_errors() -> TestResult {
    let sink = RecordingAudit::default();
    record_audit(
        &sink,
        Some("user-1"),
        "admission-waves.create",
        "admission-waves",
        Some("wave-1"),
        Some(json!({"code": "GEL1"})),
    )
    .await;
    {
        let entries = sink.entries.lock().map_err(|_| "audit lock poisoned")?;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].action, "admission-waves.create");
        assert_eq!(entries[0].resource, "admission_waves");
        assert_eq!(entries[0].resource_id.as_deref(), Some("wave-1"));
    }

    let failing_audit = RecordingAudit {
        entries: Mutex::new(Vec::new()),
        fail: true,
    };
    record_audit(&failing_audit, None, "a", "r", None, None).await;
    Ok(())
}

#[test]
fn queue_response_serializes_with_meta() -> TestResult {
    let queue_val = serde_json::to_value(QueueResponse::new(vec!["x"], QueueMeta { total: 1 }))?;
    assert_eq!(
        queue_val,
        json!({
            "statusCode": 200,
            "message": "Success",
            "data": ["x"],
            "meta": { "total": 1 }
        })
    );
    let _ = Value::Null;
    Ok(())
}
