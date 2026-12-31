use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::clients::account_provisioning::{
    AccountLookupResult, AccountProvisioningPort, AccountSummary, ProvisionAccountInput,
    ProvisionedAccount,
};
use admission_service::clients::option_lists::{OptionListKey, OptionRef};
use admission_service::clients::reference_lookup::{
    AcademicTimeline, GradeRef, NamedRef, ReferenceLookupPort,
};
use admission_service::clients::region_lookup::{RegionLookupPort, RegionRef};
use admission_service::clients::student_enrollment::{
    EnrollStudentPayload, EnrollStudentResult, StudentEnrollmentPort, StudentNis,
};
use admission_service::openapi::build_openapi_document;
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::state::AdmissionState;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use service_kit::audit_log::{AuditLogClient, AuditLogEntry};
use service_kit::error::AppError;
use service_kit::identity::{Identity, IdentityPort};
use service_kit::password::PasswordHasher;
use service_kit::storage::{HttpS3Storage, ObjectStoragePort, S3StorageConfig};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ADMIN_PERMISSIONS: [&str; 7] = [
    "admission-downloads.read",
    "admission-downloads.create",
    "admission-downloads.update",
    "admission-downloads.delete",
    "admission-landing.read",
    "admission-landing.update",
    "admission-landing.publish",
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
    async fn save_nis(&self, _: &[StudentNis], _: &str) -> Result<Vec<Uuid>, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
}

struct TestHarness {
    router: Router,
    audit: Arc<RecordingAudit>,
    admin_id: Uuid,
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

fn build_tokens(admin_id: Uuid) -> HashMap<String, Identity> {
    let mut tokens = HashMap::new();
    tokens.insert(
        "admin-token".to_owned(),
        identity(admin_id, "admin@mts241.sch.id", ADMIN_PERMISSIONS.to_vec()),
    );
    tokens.insert(
        "editor-token".to_owned(),
        identity(
            Uuid::new_v4(),
            "editor@mts241.sch.id",
            vec!["admission-landing.read", "admission-landing.update"],
        ),
    );
    tokens.insert(
        "applicant-token".to_owned(),
        identity(Uuid::new_v4(), "calon@test.id", vec!["admissions.apply"]),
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

fn build_harness(pool: PgPool, s3_uri: Option<&str>) -> TestHarness {
    let admin_id = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let platform = Arc::new(StubPlatform);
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
        account_provisioning: Arc::clone(&platform) as Arc<dyn AccountProvisioningPort>,
        reference_lookup: Arc::clone(&platform) as Arc<dyn ReferenceLookupPort>,
        region_lookup: Arc::clone(&platform) as Arc<dyn RegionLookupPort>,
        student_enrollment: platform,
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), 20, 0),
    };
    TestHarness {
        router: build_router(state),
        audit,
        admin_id,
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

async fn send_multipart_raw(
    router: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    fields: &[(&str, &str)],
    file: Option<(&str, &str, &[u8])>,
) -> Result<(StatusCode, Vec<u8>), Box<dyn std::error::Error>> {
    let boundary = "----admission-content-boundary";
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
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?.to_vec();
    Ok((status, bytes))
}

async fn send_multipart(
    router: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    fields: &[(&str, &str)],
    file: Option<(&str, &str, &[u8])>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (status, bytes) = send_multipart_raw(router, method, uri, token, fields, file).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

fn valid_png(w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    out.extend_from_slice(&13u32.to_be_bytes());
    out.extend_from_slice(b"IHDR");
    out.extend_from_slice(&w.to_be_bytes());
    out.extend_from_slice(&h.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0]);
    out
}

fn valid_jpeg(w: u16, h: u16) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 8];
    out.extend_from_slice(&h.to_be_bytes());
    out.extend_from_slice(&w.to_be_bytes());
    out.extend_from_slice(&[3, 1, 0x11, 0, 0xFF, 0xD9]);
    out
}

fn valid_webp(w: u32, h: u32) -> Vec<u8> {
    let mut out = b"RIFF\x15\x00\x00\x00WEBPVP8L".to_vec();
    out.extend_from_slice(&5u32.to_le_bytes());
    out.push(0x2F);
    let packed = (w - 1) | ((h - 1) << 14);
    out.extend_from_slice(&packed.to_le_bytes());
    out
}

fn valid_closing(image_id: Option<Uuid>) -> Value {
    let img = match image_id {
        Some(id) => json!({ "imageId": id }),
        None => json!({ "src": "/hero/rapat-orangtua.webp" }),
    };
    json!({
        "title": "Sampai bertemu.",
        "description": "Mulai dengan satu akun.",
        "registerLabel": "Mulai pendaftaran",
        "requirementsLabel": "Periksa persyaratan",
        "photo": { "image": img, "alt": "Orang tua siswa" }
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn downloads_crud_validation_order_stream_and_cleanup(pool: PgPool) -> TestResult {
    let s3 = MockServer::start().await;
    let pdf_bytes = b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n".to_vec();
    Mock::given(method("PUT"))
        .and(path_regex(r"^/admission-test/admission-downloads/.+\.pdf$"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&s3)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/admission-test/admission-downloads/.+\.pdf$"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/pdf")
                .set_body_bytes(pdf_bytes.clone()),
        )
        .mount(&s3)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/admission-test/admission-downloads/.+\.pdf$"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&s3)
        .await;

    let h = build_harness(pool.clone(), Some(&s3.uri()));

    let (forbid, _) = send_json(
        &h.router,
        Method::GET,
        "/admissions/downloads",
        Some("applicant-token"),
        None,
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    let (bad_magic, _) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/downloads",
        Some("admin-token"),
        &[("title", "Not PDF")],
        Some(("evil.pdf", "application/pdf", b"<html>not pdf</html>")),
    )
    .await?;
    assert_eq!(bad_magic, StatusCode::BAD_REQUEST);

    let mut over_10mib = b"%PDF-1.7\n".to_vec();
    over_10mib.resize(10 * 1024 * 1024 + 1, b'0');
    let (too_big_10m, _) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/downloads",
        Some("admin-token"),
        &[("title", "Too Big 10M")],
        Some(("big.pdf", "application/pdf", &over_10mib)),
    )
    .await?;
    assert_eq!(too_big_10m, StatusCode::PAYLOAD_TOO_LARGE);

    let mut over_11mib = b"%PDF-1.7\n".to_vec();
    over_11mib.resize(11 * 1024 * 1024 + 1024, b'0');
    let (too_big_11m, _) = send_multipart_raw(
        &h.router,
        Method::POST,
        "/admissions/downloads",
        Some("admin-token"),
        &[("title", "Too Big 11M")],
        Some(("huge.pdf", "application/pdf", &over_11mib)),
    )
    .await?;
    assert_eq!(too_big_11m, StatusCode::PAYLOAD_TOO_LARGE);

    let mut mid_pdf = b"%PDF-1.7\n".to_vec();
    mid_pdf.resize(1_500_000, b'a');
    let (c1_s, c1) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/downloads",
        Some("admin-token"),
        &[
            ("title", "  Brosur PPDB  "),
            ("description", "  Edisi 2026  "),
            ("isActive", "true"),
        ],
        Some(("brosur.pdf", "application/pdf", &mid_pdf)),
    )
    .await?;
    assert_eq!(c1_s, StatusCode::CREATED);
    assert_eq!(c1["data"]["title"], json!("Brosur PPDB"));
    assert_eq!(c1["data"]["description"], json!("Edisi 2026"));
    assert_eq!(c1["data"]["sortOrder"], json!(1));
    assert!(c1["data"].get("fileKey").is_none());
    let d1 = Uuid::parse_str(c1["data"]["id"].as_str().ok_or("d1")?)?;

    let (dup_s, dup_j) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/downloads",
        Some("admin-token"),
        &[("title", "brosur ppdb")],
        Some(("b.pdf", "application/pdf", &pdf_bytes)),
    )
    .await?;
    assert_eq!(dup_s, StatusCode::CONFLICT);
    assert_eq!(dup_j["code"], json!("DUPLICATE_DOWNLOAD_TITLE"));

    let (c2_s, c2) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/downloads",
        Some("admin-token"),
        &[
            ("title", "Formulir Offline"),
            ("description", "   "),
            ("isActive", "false"),
        ],
        Some(("form.pdf", "application/pdf", &pdf_bytes)),
    )
    .await?;
    assert_eq!(c2_s, StatusCode::CREATED);
    assert_eq!(c2["data"]["description"], Value::Null);
    assert_eq!(c2["data"]["isActive"], json!(false));
    let d2 = Uuid::parse_str(c2["data"]["id"].as_str().ok_or("d2")?)?;

    let (pub_list_s, pub_list) = send_json(
        &h.router,
        Method::GET,
        "/admissions/downloads/active",
        None,
        None,
    )
    .await?;
    assert_eq!(pub_list_s, StatusCode::OK);
    assert_eq!(pub_list["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(pub_list["data"][0]["id"], json!(d1));
    assert!(pub_list["data"][0].get("sortOrder").is_none());

    let (adm_list_s, adm_list) = send_json(
        &h.router,
        Method::GET,
        "/admissions/downloads",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(adm_list_s, StatusCode::OK);
    assert_eq!(adm_list["data"].as_array().map(Vec::len), Some(2));
    assert!(adm_list["data"][0].get("fileKey").is_none());

    let (inactive_stream_s, _, _) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/downloads/{d2}/file"),
        None,
        None,
    )
    .await?;
    assert_eq!(inactive_stream_s, StatusCode::NOT_FOUND);

    let (stream_s, stream_hdr, stream_bytes) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/downloads/{d1}/file"),
        None,
        None,
    )
    .await?;
    assert_eq!(stream_s, StatusCode::OK);
    assert_eq!(stream_bytes, pdf_bytes);
    assert_eq!(
        stream_hdr
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    assert_eq!(
        stream_hdr
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("public, max-age=300")
    );
    assert_eq!(
        stream_hdr
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert!(
        stream_hdr
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .starts_with("attachment; ")
    );

    let (bad_ord_s, _) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/downloads/order",
        Some("admin-token"),
        Some(json!({ "ids": [d1] })),
    )
    .await?;
    assert_eq!(bad_ord_s, StatusCode::BAD_REQUEST);

    let (ord_s, ord_j) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/downloads/order",
        Some("admin-token"),
        Some(json!({ "ids": [d2, d1] })),
    )
    .await?;
    assert_eq!(ord_s, StatusCode::OK);
    assert_eq!(ord_j["data"][0]["id"], json!(d2));
    assert_eq!(ord_j["data"][0]["sortOrder"], json!(1));
    assert_eq!(ord_j["data"][1]["id"], json!(d1));
    assert_eq!(ord_j["data"][1]["sortOrder"], json!(2));

    let old_key: String =
        sqlx::query_scalar("SELECT file_key FROM admission_downloads WHERE id = $1")
            .bind(d1)
            .fetch_one(&pool)
            .await?;

    let (patch_s, patched) = send_multipart(
        &h.router,
        Method::PATCH,
        &format!("/admissions/downloads/{d1}"),
        Some("admin-token"),
        &[("title", "Brosur Revisi"), ("description", "")],
        Some(("revisi.pdf", "application/pdf", &pdf_bytes)),
    )
    .await?;
    assert_eq!(patch_s, StatusCode::OK);
    assert_eq!(patched["data"]["title"], json!("Brosur Revisi"));
    assert_eq!(patched["data"]["description"], Value::Null);
    let new_key: String =
        sqlx::query_scalar("SELECT file_key FROM admission_downloads WHERE id = $1")
            .bind(d1)
            .fetch_one(&pool)
            .await?;
    assert_ne!(old_key, new_key);

    let (del_s, _) = send_json(
        &h.router,
        Method::DELETE,
        &format!("/admissions/downloads/{d1}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(del_s, StatusCode::NO_CONTENT);

    let requests = s3.received_requests().await.ok_or("s3 requests")?;
    let deleted_paths: Vec<&str> = requests
        .iter()
        .filter(|r| r.method.as_str() == "DELETE")
        .map(|r| r.url.path())
        .collect();
    assert!(deleted_paths.contains(&format!("/admission-test/{old_key}").as_str()));
    assert!(deleted_paths.contains(&format!("/admission-test/{new_key}").as_str()));

    let audits = h.audit.snapshot()?;
    assert!(
        audits
            .iter()
            .any(|a| a.action == "admission-downloads.create"
                && a.user_id.as_deref() == Some(&h.admin_id.to_string()))
    );
    assert!(
        audits
            .iter()
            .any(|a| a.action == "admission-downloads.update")
    );
    assert!(
        audits
            .iter()
            .any(|a| a.action == "admission-downloads.reorder")
    );
    assert!(
        audits
            .iter()
            .any(|a| a.action == "admission-downloads.delete")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn downloads_cleans_up_s3_on_db_insert_failure_and_ignores_s3_delete_error(
    pool: PgPool,
) -> TestResult {
    let s3 = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/admission-test/admission-downloads/.+\.pdf$"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&s3)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/admission-test/admission-downloads/.+\.pdf$"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&s3)
        .await;

    let h = build_harness(pool.clone(), Some(&s3.uri()));

    sqlx::query(
        "CREATE OR REPLACE FUNCTION fail_dl_insert() RETURNS trigger AS $$ \
         BEGIN RAISE EXCEPTION 'db insert failure'; END; $$ LANGUAGE plpgsql",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "CREATE TRIGGER trg_fail_dl_insert BEFORE INSERT ON admission_downloads \
         FOR EACH ROW EXECUTE FUNCTION fail_dl_insert()",
    )
    .execute(&pool)
    .await?;

    let pdf_bytes = b"%PDF-1.7\nbody".to_vec();
    let (fail_s, _) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/downloads",
        Some("admin-token"),
        &[("title", "Will Rollback")],
        Some(("fail.pdf", "application/pdf", &pdf_bytes)),
    )
    .await?;
    assert_eq!(fail_s, StatusCode::INTERNAL_SERVER_ERROR);

    let s3_del = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/admission-test/admission-downloads/.+\.pdf$"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&s3_del)
        .await;
    sqlx::query("DROP TRIGGER trg_fail_dl_insert ON admission_downloads")
        .execute(&pool)
        .await?;
    let dl_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_downloads (id, title, file_key, file_name, size_bytes, sort_order) \
         VALUES ($1, 'Keep Going', 'admission-downloads/k.pdf', 'k.pdf', 10, 1)",
    )
    .bind(dl_id)
    .execute(&pool)
    .await?;
    let h_del = build_harness(pool.clone(), Some(&s3_del.uri()));
    let (del_s, _) = send_json(
        &h_del.router,
        Method::DELETE,
        &format!("/admissions/downloads/{dl_id}"),
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(del_s, StatusCode::NO_CONTENT);
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*)::bigint FROM admission_downloads")
        .fetch_one(&pool)
        .await?;
    assert_eq!(remaining, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn landing_fresh_defaults_draft_publish_discard_and_image_upload(pool: PgPool) -> TestResult {
    let s3 = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/admission-test/admission-landing/.+$"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&s3)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/admission-test/admission-landing/.+$"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&s3)
        .await;

    let h = build_harness(pool.clone(), Some(&s3.uri()));

    let (pub_empty_s, pub_empty_hdr, pub_empty) =
        send(&h.router, Method::GET, "/admissions/landing", None, None).await?;
    assert_eq!(pub_empty_s, StatusCode::OK);
    assert_eq!(
        pub_empty_hdr
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("public, max-age=60")
    );
    let pub_empty_json: Value = serde_json::from_slice(&pub_empty)?;
    let all = ["hero", "life", "info", "steps", "faq", "stories", "closing"];
    let fresh = &pub_empty_json["data"];
    assert_eq!(fresh["defaultSections"], json!(all));
    assert_eq!(fresh["steps"]["items"][0]["title"], "Buat akun");

    let (draft_empty_s, draft_empty) = send_json(
        &h.router,
        Method::GET,
        "/admissions/landing/draft",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(draft_empty_s, StatusCode::OK);
    assert_eq!(draft_empty["data"]["hasUnpublishedChanges"], json!(false));
    assert_eq!(draft_empty["data"]["publishedAt"], Value::Null);
    assert_eq!(draft_empty["data"]["sections"]["faq"], Value::Null);
    assert_eq!(draft_empty["data"]["defaults"]["faq"], fresh["faq"]);

    let (pub_conflict_s, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/landing/publish",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(pub_conflict_s, StatusCode::CONFLICT);

    let (bad_purpose_s, _) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/landing/images",
        Some("admin-token"),
        &[("purpose", "avatar")],
        Some(("a.png", "image/png", &valid_png(100, 100))),
    )
    .await?;
    assert_eq!(bad_purpose_s, StatusCode::BAD_REQUEST);

    let (over_40m_s, _) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/landing/images",
        Some("admin-token"),
        &[("purpose", "photo")],
        Some(("big.png", "image/png", &valid_png(8000, 5001))),
    )
    .await?;
    assert_eq!(over_40m_s, StatusCode::BAD_REQUEST);

    let jpg_bytes = valid_jpeg(800, 600);
    let png_bytes = valid_png(1080, 1920);
    let webp_bytes = valid_webp(1200, 900);
    let mut img_ids = Vec::new();
    for (fname, mime, bytes, expected_w, expected_h) in [
        ("p1.jpg", "image/jpeg", jpg_bytes.as_slice(), 800, 600),
        ("p2.png", "image/png", png_bytes.as_slice(), 1080, 1920),
        ("p3.webp", "image/webp", webp_bytes.as_slice(), 1200, 900),
    ] {
        let (up_s, up_j) = send_multipart(
            &h.router,
            Method::POST,
            "/admissions/landing/images",
            Some("admin-token"),
            &[("purpose", "photo")],
            Some((fname, mime, bytes)),
        )
        .await?;
        assert_eq!(up_s, StatusCode::CREATED);
        assert_eq!(up_j["data"]["width"], json!(expected_w));
        assert_eq!(up_j["data"]["height"], json!(expected_h));
        assert_eq!(up_j["data"]["sizeBytes"], json!(bytes.len()));
        assert!(up_j["data"].get("fileKey").is_none());
        let id = Uuid::parse_str(up_j["data"]["id"].as_str().ok_or("img id")?)?;
        let stored_mime: String =
            sqlx::query_scalar("SELECT mime_type FROM admission_landing_images WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(stored_mime, mime);
        img_ids.push(id);
    }

    let first_key: String =
        sqlx::query_scalar("SELECT file_key FROM admission_landing_images WHERE id = $1")
            .bind(img_ids[0])
            .fetch_one(&pool)
            .await?;
    Mock::given(method("GET"))
        .and(path(format!("/admission-test/{first_key}")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(jpg_bytes.clone()))
        .mount(&s3)
        .await;

    let (img_s, img_hdr, img_body) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/landing/images/{}", img_ids[0]),
        None,
        None,
    )
    .await?;
    assert_eq!(img_s, StatusCode::OK);
    assert_eq!(img_body, jpg_bytes);
    assert_eq!(
        img_hdr
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("image/jpeg")
    );
    assert_eq!(
        img_hdr
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        img_hdr
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("public, max-age=31536000, immutable")
    );

    let (missing_img_s, _, _) = send(
        &h.router,
        Method::GET,
        &format!("/admissions/landing/images/{}", Uuid::new_v4()),
        None,
        None,
    )
    .await?;
    assert_eq!(missing_img_s, StatusCode::NOT_FOUND);

    let (missing_ref_s, _) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/landing/sections/closing",
        Some("editor-token"),
        Some(json!({ "content": valid_closing(Some(Uuid::new_v4())) })),
    )
    .await?;
    assert_eq!(missing_ref_s, StatusCode::BAD_REQUEST);

    let (unknown_sec_s, _) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/landing/sections/footer",
        Some("editor-token"),
        Some(json!({ "content": {} })),
    )
    .await?;
    assert_eq!(unknown_sec_s, StatusCode::BAD_REQUEST);

    let (bad_schema_s, _) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/landing/sections/faq",
        Some("editor-token"),
        Some(json!({ "content": { "title": "FAQ", "description": "D", "items": [] } })),
    )
    .await?;
    assert_eq!(bad_schema_s, StatusCode::BAD_REQUEST);

    let (save_s, save_j) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/landing/sections/closing",
        Some("editor-token"),
        Some(json!({ "content": valid_closing(Some(img_ids[0])) })),
    )
    .await?;
    assert_eq!(save_s, StatusCode::OK);
    assert_eq!(save_j["data"]["hasUnpublishedChanges"], json!(true));
    assert_eq!(
        save_j["data"]["sections"]["closing"]["photo"]["image"]["imageId"],
        json!(img_ids[0])
    );

    let (forbid_pub_s, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/landing/publish",
        Some("editor-token"),
        None,
    )
    .await?;
    assert_eq!(forbid_pub_s, StatusCode::FORBIDDEN);

    let (pub_s, pub_j) = send_json(
        &h.router,
        Method::POST,
        "/admissions/landing/publish",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(pub_s, StatusCode::OK);
    assert_eq!(pub_j["data"]["hasUnpublishedChanges"], json!(false));
    assert!(pub_j["data"]["publishedAt"].is_string());

    let (pub_get_s, pub_get) =
        send_json(&h.router, Method::GET, "/admissions/landing", None, None).await?;
    assert_eq!(pub_get_s, StatusCode::OK);
    assert_eq!(
        pub_get["data"]["closing"]["photo"]["image"]["imageId"],
        json!(img_ids[0])
    );

    let (save_v2_s, _) = send_json(
        &h.router,
        Method::PUT,
        "/admissions/landing/sections/closing",
        Some("editor-token"),
        Some(json!({ "content": valid_closing(None) })),
    )
    .await?;
    assert_eq!(save_v2_s, StatusCode::OK);

    let (discard_s, discard_j) = send_json(
        &h.router,
        Method::POST,
        "/admissions/landing/discard",
        Some("editor-token"),
        None,
    )
    .await?;
    assert_eq!(discard_s, StatusCode::OK);
    assert_eq!(discard_j["data"]["hasUnpublishedChanges"], json!(false));
    assert_eq!(
        discard_j["data"]["sections"]["closing"]["photo"]["image"]["imageId"],
        json!(img_ids[0])
    );

    let audits = h.audit.snapshot()?;
    assert!(
        audits
            .iter()
            .any(|a| a.action == "admission-landing.publish"
                && a.user_id.as_deref() == Some(&h.admin_id.to_string()))
    );
    assert!(
        audits
            .iter()
            .any(|a| a.action == "admission-landing.discard")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn landing_gc_deletes_only_unreferenced_images_older_than_24h(pool: PgPool) -> TestResult {
    let s3 = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/admission-test/admission-landing/.+$"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&s3)
        .await;
    let h = build_harness(pool.clone(), Some(&s3.uri()));

    let (keep_pub, keep_draft, keep_young, delete_old) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let old_ts = Timestamp::now() - SignedDuration::from_hours(25);
    let fresh_ts = Timestamp::now() - SignedDuration::from_hours(23);
    for (id, ts) in [
        (keep_pub, old_ts),
        (keep_draft, old_ts),
        (keep_young, fresh_ts),
        (delete_old, old_ts),
    ] {
        sqlx::query(
            "INSERT INTO admission_landing_images (id, file_key, mime_type, width, height, size_bytes, created_at, created_by_id) \
             VALUES ($1, $2, 'image/webp', 100, 100, 50, $3, $4)",
        )
        .bind(id)
        .bind(format!("admission-landing/{id}.webp"))
        .bind(jiff_sqlx::Timestamp::from(ts))
        .bind(h.admin_id)
        .execute(&pool)
        .await?;
    }

    sqlx::query(
        "INSERT INTO admission_landing_sections (key, published, draft) VALUES ('closing', $1, $2)",
    )
    .bind(valid_closing(Some(keep_pub)))
    .bind(valid_closing(Some(keep_draft)))
    .execute(&pool)
    .await?;

    let (discard_s, _) = send_json(
        &h.router,
        Method::POST,
        "/admissions/landing/discard",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(discard_s, StatusCode::OK);

    let remaining_after_discard: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM admission_landing_images ORDER BY id")
            .fetch_all(&pool)
            .await?;
    assert!(remaining_after_discard.contains(&keep_pub));
    assert!(remaining_after_discard.contains(&keep_young));
    assert!(!remaining_after_discard.contains(&keep_draft));
    assert!(!remaining_after_discard.contains(&delete_old));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn landing_image_cleans_up_s3_on_db_error_and_gc_keeps_row_if_s3_delete_fails(
    pool: PgPool,
) -> TestResult {
    let s3 = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/admission-test/admission-landing/.+$"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&s3)
        .await;
    Mock::given(method("DELETE"))
        .and(path_regex(r"^/admission-test/admission-landing/.+$"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&s3)
        .await;
    let h = build_harness(pool.clone(), Some(&s3.uri()));

    sqlx::query(
        "CREATE OR REPLACE FUNCTION fail_img_insert() RETURNS trigger AS $$ \
         BEGIN RAISE EXCEPTION 'img db error'; END; $$ LANGUAGE plpgsql",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "CREATE TRIGGER trg_fail_img_insert BEFORE INSERT ON admission_landing_images \
         FOR EACH ROW EXECUTE FUNCTION fail_img_insert()",
    )
    .execute(&pool)
    .await?;
    let (up_err_s, _) = send_multipart(
        &h.router,
        Method::POST,
        "/admissions/landing/images",
        Some("admin-token"),
        &[("purpose", "photo")],
        Some(("p.png", "image/png", &valid_png(200, 200))),
    )
    .await?;
    assert_eq!(up_err_s, StatusCode::INTERNAL_SERVER_ERROR);
    sqlx::query("DROP TRIGGER trg_fail_img_insert ON admission_landing_images")
        .execute(&pool)
        .await?;

    let s3_partial = MockServer::start().await;
    let (fail_id, ok_id) = (Uuid::new_v4(), Uuid::new_v4());
    Mock::given(method("DELETE"))
        .and(path(format!(
            "/admission-test/admission-landing/{fail_id}.webp"
        )))
        .respond_with(ResponseTemplate::new(500))
        .mount(&s3_partial)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!(
            "/admission-test/admission-landing/{ok_id}.webp"
        )))
        .respond_with(ResponseTemplate::new(204))
        .mount(&s3_partial)
        .await;

    let old_ts = Timestamp::now() - SignedDuration::from_hours(30);
    for id in [fail_id, ok_id] {
        sqlx::query(
            "INSERT INTO admission_landing_images (id, file_key, mime_type, width, height, size_bytes, created_at, created_by_id) \
             VALUES ($1, $2, 'image/webp', 50, 50, 20, $3, $4)",
        )
        .bind(id)
        .bind(format!("admission-landing/{id}.webp"))
        .bind(jiff_sqlx::Timestamp::from(old_ts))
        .bind(h.admin_id)
        .execute(&pool)
        .await?;
    }
    sqlx::query("INSERT INTO admission_landing_sections (key, draft) VALUES ('closing', $1)")
        .bind(valid_closing(None))
        .execute(&pool)
        .await?;

    let h_partial = build_harness(pool.clone(), Some(&s3_partial.uri()));
    let (pub_s, _) = send_json(
        &h_partial.router,
        Method::POST,
        "/admissions/landing/publish",
        Some("admin-token"),
        None,
    )
    .await?;
    assert_eq!(pub_s, StatusCode::OK);
    let left: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM admission_landing_images")
        .fetch_all(&pool)
        .await?;
    assert_eq!(left, vec![fail_id]);
    Ok(())
}

#[test]
fn openapi_document_includes_all_14_content_operations() -> TestResult {
    let doc = build_openapi_document();
    let json_val = serde_json::to_value(doc)?;
    let paths = json_val["paths"].as_object().ok_or("paths")?;
    let expected = [
        "/admissions/downloads/active",
        "/admissions/downloads/{id}/file",
        "/admissions/downloads",
        "/admissions/downloads/order",
        "/admissions/downloads/{id}",
        "/admissions/landing",
        "/admissions/landing/images/{id}",
        "/admissions/landing/draft",
        "/admissions/landing/sections/{key}",
        "/admissions/landing/images",
        "/admissions/landing/publish",
        "/admissions/landing/discard",
    ];
    for p in expected {
        assert!(paths.contains_key(p), "missing OpenAPI path {p}");
    }
    Ok(())
}
