use std::sync::{Arc, Mutex};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::clients::account_provisioning::{
    AccountLookupResult, AccountProvisioningPort, AccountSummary, HttpAccountProvisioning,
    ProvisionAccountInput, ProvisionedAccount,
};
use admission_service::clients::option_lists::{OptionListKey, OptionRef};
use admission_service::clients::reference_lookup::{
    AcademicTimeline, GradeRef, NamedRef, ReferenceLookupPort,
};
use admission_service::clients::region_lookup::{RegionLookupPort, RegionRef};
use admission_service::clients::student_enrollment::{
    EnrollStudentPayload, EnrollStudentResult, StudentEnrollmentPort, StudentNis,
};
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::state::AdmissionState;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use service_kit::audit_log::{AuditLogClient, AuditLogEntry};
use service_kit::error::AppError;
use service_kit::identity::{Identity, IdentityPort};
use service_kit::password::PasswordHasher;
use service_kit::service_client::ServiceClient;
use service_kit::storage::{HttpS3Storage, S3StorageConfig};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct StubIdentity;

impl IdentityPort for StubIdentity {
    fn resolve<'life0, 'life1, 'async_trait>(
        &'life0 self,
        _access_token: &'life1 str,
    ) -> std::pin::Pin<
        Box<dyn Future<Output = Result<Option<Identity>, AppError>> + Send + 'async_trait>,
    >
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async { Ok(None) })
    }
}

struct NoopAudit;

impl AuditLogClient for NoopAudit {
    fn create<'life0, 'async_trait>(
        &'life0 self,
        _entry: AuditLogEntry,
    ) -> std::pin::Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'async_trait>>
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

struct StubAccountPort {
    inner: HttpAccountProvisioning,
    take_back_status: u16,
    take_back_calls: Arc<Mutex<Vec<Uuid>>>,
}

#[async_trait]
impl AccountProvisioningPort for StubAccountPort {
    async fn provision(
        &self,
        input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError> {
        self.inner.provision(input).await
    }
    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        self.inner.deprovision(user_id).await
    }
    async fn take_back(&self, user_id: Uuid) -> Result<(), AppError> {
        if let Ok(mut calls) = self.take_back_calls.lock() {
            calls.push(user_id);
        }
        if self.take_back_status == 204 {
            Ok(())
        } else {
            Err(AppError::service_unavailable("IDENTITY_UNAVAILABLE"))
        }
    }
    async fn lookup(&self, username: &str) -> Result<AccountLookupResult, AppError> {
        self.inner.lookup(username).await
    }
    async fn find_summary(&self, user_id: Uuid) -> Result<Option<AccountSummary>, AppError> {
        self.inner.find_summary(user_id).await
    }
}

struct StubReference;

#[async_trait]
impl ReferenceLookupPort for StubReference {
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

struct StubRegion;

#[async_trait]
impl RegionLookupPort for StubRegion {
    async fn by_codes(&self, _: &[String]) -> Result<Vec<RegionRef>, AppError> {
        Ok(Vec::new())
    }
}

async fn seed_open_wave(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    let wave_id = Uuid::new_v4();
    let today = admission_service::shared::time::admission_today(&jakarta_tz());
    let start = today.saturating_sub(jiff::Span::new().days(10));
    let end = today.saturating_add(jiff::Span::new().days(30));
    sqlx::query(
        "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, true)",
    )
    .bind(wave_id)
    .bind("Gelombang R39")
    .bind("R39")
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Date::from(start))
    .bind(jiff_sqlx::Date::from(end))
    .bind(5_i32)
    .bind(100_000_i64)
    .execute(pool)
    .await?;
    Ok(wave_id)
}

fn build_harness(
    pool: PgPool,
    upstream_uri: &str,
    take_back_status: u16,
) -> (Router, Arc<Mutex<Vec<Uuid>>>) {
    let client = ServiceClient::new(
        reqwest::Client::new(),
        "prov-secret".to_owned(),
        Duration::from_secs(5),
    );
    let take_back_calls = Arc::new(Mutex::new(Vec::new()));
    let provisioning: Arc<dyn AccountProvisioningPort> = Arc::new(StubAccountPort {
        inner: HttpAccountProvisioning::new(client.clone(), upstream_uri),
        take_back_status,
        take_back_calls: Arc::clone(&take_back_calls),
    });
    let state = AdmissionState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        provisioning_token: "prov-secret".to_owned(),
        identity: Arc::new(StubIdentity),
        audit_log: Arc::new(NoopAudit),
        storage: Arc::new(HttpS3Storage::new(
            reqwest::Client::new(),
            S3StorageConfig {
                endpoint: "http://127.0.0.1:9".to_owned(),
                region: "us-east-1".to_owned(),
                bucket: "admission-test".to_owned(),
                access_key_id: "ak-test".to_owned(),
                secret_access_key: "sk-test".to_owned(),
            },
            Duration::from_secs(2),
        )),
        account_provisioning: provisioning,
        reference_lookup: Arc::new(StubReference),
        region_lookup: Arc::new(StubRegion),
        student_enrollment: Arc::new(StubEnrollment),
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), 20, 0),
    };
    (build_router(state), take_back_calls)
}

async fn send_json(
    router: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    let req = if let Some(payload) = body {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        builder.body(Body::from(serde_json::to_vec(&payload)?))?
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

async fn seed_colliding_application(pool: &PgPool, wave_id: Uuid, uid: Uuid) -> TestResult {
    sqlx::query(
        "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
         VALUES ($1, $2, $3, $4, 'Seed', 'SUBMITTED')",
    )
    .bind(Uuid::new_v4())
    .bind(uid)
    .bind(wave_id)
    .bind(format!("R39-{}", &Uuid::new_v4().simple().to_string()[..8]))
    .execute(pool)
    .await?;
    Ok(())
}

async fn mount_register_mocks(server: &MockServer, uid: Uuid) -> TestResult {
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "message": "Success",
            "data": { "usernameTaken": false }
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "message": "Success",
            "data": { "id": uid }
        })))
        .mount(server)
        .await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn applicant_registration_failure_takes_back_account(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let uid = Uuid::new_v4();
    mount_register_mocks(&server, uid).await?;
    let wave_id = seed_open_wave(&pool).await?;
    seed_colliding_application(&pool, wave_id, uid).await?;
    let (router, calls) = build_harness(pool, &server.uri(), 204);
    let (status, body) = send_json(
        &router,
        Method::POST,
        "/admissions/register",
        Some(json!({
            "fullName": "Calon Gagal",
            "email": "gagal@example.com",
            "password": "Password123!",
            "passwordConfirm": "Password123!"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "DUPLICATE_RECORD");
    assert_eq!(
        calls.lock().map_err(|_| "lock poisoned")?.as_slice(),
        &[uid]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn applicant_take_back_failure_falls_back_to_deprovision(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let uid = Uuid::new_v4();
    mount_register_mocks(&server, uid).await?;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{uid}")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    let wave_id = seed_open_wave(&pool).await?;
    seed_colliding_application(&pool, wave_id, uid).await?;
    let (router, calls) = build_harness(pool, &server.uri(), 503);
    let (status, body) = send_json(
        &router,
        Method::POST,
        "/admissions/register",
        Some(json!({
            "fullName": "Calon Gagal",
            "email": "gagal2@example.com",
            "password": "Password123!",
            "passwordConfirm": "Password123!"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "DUPLICATE_RECORD");
    assert_eq!(
        calls.lock().map_err(|_| "lock poisoned")?.as_slice(),
        &[uid]
    );
    server.verify().await;
    Ok(())
}
