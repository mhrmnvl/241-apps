use std::collections::HashMap;
use std::net::TcpListener;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{
    AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, HeaderName,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Method, Request, StatusCode};
use axum::response::Response;
use correspondence_service::app::build_router;
use correspondence_service::clients::academic_lookup::HttpAcademicLookup;
use correspondence_service::clients::employee_lookup::HttpEmployeeLookup;
use correspondence_service::clients::identity_lookup::HttpIdentityLookup;
use correspondence_service::clients::student_lookup::HttpStudentLookup;
use correspondence_service::openapi::build_openapi_document;
use correspondence_service::state::CorrespondenceState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SAMPLE_PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3, 4];
const SAMPLE_PDF: &[u8] = b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF\n";
const BOUNDARY: &str = "----correspondence-e2e-boundary";
const HTTP_METHODS: [&str; 8] = [
    "get", "post", "put", "patch", "delete", "options", "head", "trace",
];

#[derive(Default)]
struct InMemoryStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
}

#[async_trait]
impl ObjectStoragePort for InMemoryStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.objects.lock().await.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        self.objects
            .lock()
            .await
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

fn make_app(
    pool: PgPool,
    identity_uri: &str,
    upstream_uri: &str,
    storage: Arc<dyn ObjectStoragePort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-e2e".to_owned(), Duration::from_secs(3));
    let state = CorrespondenceState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-e2e".to_owned(),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            identity_uri,
            "prov-e2e".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            identity_uri,
            "prov-e2e".to_owned(),
            Duration::from_secs(3),
        )),
        storage,
        identity_lookup: Arc::new(HttpIdentityLookup::new(
            client.clone(),
            upstream_uri.to_owned(),
            Duration::ZERO,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            Some(upstream_uri.to_owned()),
            Duration::ZERO,
        )),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            client.clone(),
            Some(upstream_uri.to_owned()),
            Duration::ZERO,
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            client,
            Some(upstream_uri.to_owned()),
            Duration::ZERO,
        )),
    };
    Ok(build_router(state))
}

async fn mount_identity(
    server: &MockServer,
    token: &str,
    user_id: Uuid,
    roles: &[&str],
    perms: &[&str],
) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "user@mts241",
                "sessionId": "sess-e2e",
                "roles": roles,
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
    let school = json!({ "name": "MTs Persis 241 Al-Ikhlash" });
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": school })))
        .mount(server)
        .await;
}

async fn mount_audit_ok(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(server)
        .await;
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        req = req.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    let payload = if let Some(val) = body {
        req = req.header(CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

fn build_multipart_body(file_name: &str, content_type: &str, content: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(content.len() + 256);
    out.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
    out.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    out.extend_from_slice(content);
    out.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    out
}

async fn send_multipart(
    app: &Router,
    uri: &str,
    bearer: &str,
    file_name: &str,
    content_type: &str,
    content: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let body = build_multipart_body(file_name, content_type, content);
    let body_len = body.len();
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {bearer}"))
        .header(CONTENT_LENGTH, body_len)
        .header(
            CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn fetch_raw(
    app: &Router,
    uri: &str,
    bearer: &str,
) -> Result<Response, Box<dyn std::error::Error>> {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {bearer}"))
        .body(Body::empty())?;
    Ok(app.clone().oneshot(req).await?)
}

fn header_str(resp: &Response, name: HeaderName) -> Option<&str> {
    resp.headers().get(name).and_then(|v| v.to_str().ok())
}

async fn seeded_category_id(pool: &PgPool) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid = sqlx::query_scalar(
        "SELECT id FROM letter_categories WHERE code = 'SPem' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    Ok(id)
}

async fn assert_unreachable_and_500_identity_fail_closed(pool: &PgPool) -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let closed_addr = listener.local_addr()?;
    drop(listener);
    let dead_uri = format!("http://{closed_addr}");
    let dead_app = make_app(
        pool.clone(),
        &dead_uri,
        &dead_uri,
        Arc::new(InMemoryStorage::default()),
    )?;
    let (status_unreachable, _) = send_json(
        &dead_app,
        Method::GET,
        "/correspondence/categories",
        Some("tok-any"),
        None,
    )
    .await?;
    assert_eq!(status_unreachable, StatusCode::SERVICE_UNAVAILABLE);

    let err_mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&err_mock)
        .await;
    let err_app = make_app(
        pool.clone(),
        &err_mock.uri(),
        &err_mock.uri(),
        Arc::new(InMemoryStorage::default()),
    )?;
    let (status_500, _) = send_json(
        &err_app,
        Method::GET,
        "/correspondence/categories",
        Some("tok-boom"),
        None,
    )
    .await?;
    assert_eq!(status_500, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_fail_closed_503_401_403_and_super_admin_sign_digital(pool: PgPool) -> TestResult {
    assert_unreachable_and_500_identity_fail_closed(&pool).await?;

    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": "tok-invalid" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "active": false }
        })))
        .mount(&mock)
        .await;
    mount_identity(&mock, "tok-noperm", Uuid::new_v4(), &[], &[]).await;
    mount_identity(
        &mock,
        "tok-staff",
        Uuid::new_v4(),
        &[],
        &[
            "correspondence-letters.read",
            "correspondence-letters.create",
        ],
    )
    .await;
    mount_identity(&mock, "tok-super", Uuid::new_v4(), &["SUPER_ADMIN"], &[]).await;

    let category_id = seeded_category_id(&pool).await?;
    let app = make_app(
        pool,
        &mock.uri(),
        &mock.uri(),
        Arc::new(InMemoryStorage::default()),
    )?;

    let (missing_401, _) =
        send_json(&app, Method::GET, "/correspondence/categories", None, None).await?;
    assert_eq!(missing_401, StatusCode::UNAUTHORIZED);

    let (invalid_401, _) = send_json(
        &app,
        Method::GET,
        "/correspondence/categories",
        Some("tok-invalid"),
        None,
    )
    .await?;
    assert_eq!(invalid_401, StatusCode::UNAUTHORIZED);

    let (noperm_403, _) = send_json(
        &app,
        Method::GET,
        "/correspondence/categories",
        Some("tok-noperm"),
        None,
    )
    .await?;
    assert_eq!(noperm_403, StatusCode::FORBIDDEN);

    let digital_payload = json!({
        "categoryId": category_id,
        "subject": "Undangan TTD Digital",
        "useDigitalSignature": true
    });
    let (staff_403, _) = send_json(
        &app,
        Method::POST,
        "/correspondence/outgoing-letters",
        Some("tok-staff"),
        Some(digital_payload.clone()),
    )
    .await?;
    assert_eq!(staff_403, StatusCode::FORBIDDEN);

    let (super_201, created) = send_json(
        &app,
        Method::POST,
        "/correspondence/outgoing-letters",
        Some("tok-super"),
        Some(digital_payload),
    )
    .await?;
    assert_eq!(super_201, StatusCode::CREATED);
    assert_eq!(created["data"]["useDigitalSignature"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_opens_for_read_own_and_refuses_others(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        "tok-read-own",
        Uuid::new_v4(),
        &[],
        &["correspondence-dispositions.read-own"],
    )
    .await;
    mount_identity(
        &mock,
        "tok-settings-read",
        Uuid::new_v4(),
        &[],
        &["correspondence-settings.read"],
    )
    .await;

    let (uri, files) = (mock.uri(), Arc::new(InMemoryStorage::default()));
    let app = make_app(pool, &uri, &uri, files)?;

    let (dash_200, dash_body) = send_json(
        &app,
        Method::GET,
        "/correspondence/dashboard",
        Some("tok-read-own"),
        None,
    )
    .await?;
    assert_eq!(dash_200, StatusCode::OK);
    assert_eq!(dash_body["data"]["incomingCount"], 0);

    let (mine_200, mine_body) = send_json(
        &app,
        Method::GET,
        "/correspondence/me/dispositions",
        Some("tok-read-own"),
        None,
    )
    .await?;
    assert_eq!(mine_200, StatusCode::OK);
    assert_eq!(mine_body["meta"]["total"], 0);

    let (dash_403, refused) = send_json(
        &app,
        Method::GET,
        "/correspondence/dashboard",
        Some("tok-settings-read"),
        None,
    )
    .await?;
    assert_eq!(dash_403, StatusCode::FORBIDDEN);
    assert_eq!(refused["code"], "FORBIDDEN");
    Ok(())
}

async fn assert_upload_rejected_types(app: &Router, file_uri: &str) -> TestResult {
    let spoofed_html = b"<html><script>alert(1)</script></html>";
    let (spoof_img, spoof_img_body) = send_multipart(
        app,
        "/correspondence/settings/assets/logo",
        "tok-all",
        "fake.png",
        "image/png",
        spoofed_html,
    )
    .await?;
    assert_eq!(spoof_img, StatusCode::BAD_REQUEST);
    assert_eq!(spoof_img_body["code"], "INVALID_FILE_TYPE");

    let (spoof_doc, spoof_doc_body) = send_multipart(
        app,
        file_uri,
        "tok-all",
        "fake.pdf",
        "application/pdf",
        spoofed_html,
    )
    .await?;
    assert_eq!(spoof_doc, StatusCode::BAD_REQUEST);
    assert_eq!(spoof_doc_body["code"], "INVALID_FILE_TYPE");

    let mut docx = b"PK\x03\x04[Content_Types].xmlword/document.xml".to_vec();
    docx.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06, 0x00, 0x00]);
    let (docx_status, docx_body) = send_multipart(
        app,
        file_uri,
        "tok-all",
        "surat.docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        &docx,
    )
    .await?;
    assert_eq!(docx_status, StatusCode::BAD_REQUEST);
    assert_eq!(docx_body["code"], "INVALID_FILE_TYPE");
    Ok(())
}

async fn assert_upload_size_limits(app: &Router, file_uri: &str) -> TestResult {
    let mut pdf_over_5mb = b"%PDF-1.4\n".to_vec();
    pdf_over_5mb.resize(5 * 1024 * 1024 + 1024, b' ');
    let (over_5mb_status, over_5mb_body) = send_multipart(
        app,
        file_uri,
        "tok-all",
        "over5mb.pdf",
        "application/pdf",
        &pdf_over_5mb,
    )
    .await?;
    assert_eq!(over_5mb_status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(over_5mb_body["code"], "FILE_TOO_LARGE");

    let mut pdf_over_6mb = b"%PDF-1.4\n".to_vec();
    pdf_over_6mb.resize(6 * 1024 * 1024 + 4096, b' ');
    let (over_6mb_status, _) = send_multipart(
        app,
        file_uri,
        "tok-all",
        "over6mb.pdf",
        "application/pdf",
        &pdf_over_6mb,
    )
    .await?;
    assert_eq!(over_6mb_status, StatusCode::PAYLOAD_TOO_LARGE);

    let (json_over_1mb, _) = send_json(
        app,
        Method::POST,
        "/correspondence/incoming-letters",
        Some("tok-all"),
        Some(json!({
            "originLetterNumber": "002/EXT/2026",
            "letterDate": "2026-08-10",
            "senderName": "Kemenag",
            "subject": "Oversized JSON",
            "summary": "x".repeat(1_200_000)
        })),
    )
    .await?;
    assert_eq!(json_over_1mb, StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn multipart_upload_enforces_5mb_magic_bytes_and_6mb_body_limit(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    mount_identity(
        &mock,
        "tok-all",
        Uuid::new_v4(),
        &[],
        &[
            "correspondence-settings.manage",
            "correspondence-incoming.create",
            "correspondence-incoming.update",
        ],
    )
    .await;

    let app = make_app(
        pool,
        &mock.uri(),
        &mock.uri(),
        Arc::new(InMemoryStorage::default()),
    )?;

    let (png_200, png_body) = send_multipart(
        &app,
        "/correspondence/settings/assets/logo",
        "tok-all",
        "logo.png",
        "image/png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(png_200, StatusCode::OK);
    assert!(png_body["data"]["logoStorageKey"].as_str().is_some());

    let (inc_201, inc_body) = send_json(
        &app,
        Method::POST,
        "/correspondence/incoming-letters",
        Some("tok-all"),
        Some(json!({
            "originLetterNumber": "001/EXT/2026",
            "letterDate": "2026-08-10",
            "senderName": "Kemenag",
            "subject": "Undangan Rapat"
        })),
    )
    .await?;
    assert_eq!(inc_201, StatusCode::CREATED);
    let incoming_id = inc_body["data"]["id"]
        .as_str()
        .ok_or("missing incoming id")?;

    let file_uri = format!("/correspondence/incoming-letters/{incoming_id}/file");
    let mut pdf_2_5mb = b"%PDF-1.4\n".to_vec();
    pdf_2_5mb.resize(2_621_440, b'0');
    pdf_2_5mb.extend_from_slice(b"\n%%EOF\n");
    let (pdf_200, pdf_body) = send_multipart(
        &app,
        &file_uri,
        "tok-all",
        "scan-besar.pdf",
        "application/pdf",
        &pdf_2_5mb,
    )
    .await?;
    assert_eq!(pdf_200, StatusCode::OK);
    assert_eq!(pdf_body["data"]["fileMimeType"], "application/pdf");

    assert_upload_rejected_types(&app, &file_uri).await?;
    assert_upload_size_limits(&app, &file_uri).await
}

struct DownloadFixtures {
    signer: String,
    outgoing: String,
    incoming: String,
    disposition: String,
}

async fn setup_signer_and_logo_fixture(app: &Router) -> Result<String, Box<dyn std::error::Error>> {
    let (logo_ok, _) = send_multipart(
        app,
        "/correspondence/settings/assets/logo",
        "tok-admin",
        "logo.png",
        "image/png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(logo_ok, StatusCode::OK);

    let (signer_201, signer_body) = send_json(
        app,
        Method::POST,
        "/correspondence/signers",
        Some("tok-admin"),
        Some(json!({ "name": "H. Ahmad", "title": "Kepala Madrasah", "isDefault": true })),
    )
    .await?;
    assert_eq!(signer_201, StatusCode::CREATED);
    let signer = signer_body["data"]["id"]
        .as_str()
        .ok_or("missing signer id")?
        .to_owned();
    let (sig_ok, _) = send_multipart(
        app,
        &format!("/correspondence/signers/{signer}/signature"),
        "tok-admin",
        "ttd.png",
        "image/png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(sig_ok, StatusCode::OK);
    Ok(signer)
}

async fn setup_issued_outgoing_fixture(
    app: &Router,
    category_id: Uuid,
    signer: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let (out_201, out_body) = send_json(
        app,
        Method::POST,
        "/correspondence/outgoing-letters",
        Some("tok-admin"),
        Some(json!({
            "categoryId": category_id,
            "subject": "Surat Resmi",
            "bodyHtml": "<p>Isi surat</p>",
            "signerId": signer,
            "issueImmediately": true
        })),
    )
    .await?;
    assert_eq!(out_201, StatusCode::CREATED);
    let outgoing = out_body["data"]["id"]
        .as_str()
        .ok_or("missing outgoing id")?
        .to_owned();
    let (arc_ok, _) = send_multipart(
        app,
        &format!("/correspondence/outgoing-letters/{outgoing}/archive-file"),
        "tok-admin",
        "arsip-resmi.pdf",
        "application/pdf",
        SAMPLE_PDF,
    )
    .await?;
    assert_eq!(arc_ok, StatusCode::OK);
    Ok(outgoing)
}

async fn setup_incoming_download_fixtures(
    app: &Router,
    assignee_id: Uuid,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let (inc_201, inc_body) = send_json(
        app,
        Method::POST,
        "/correspondence/incoming-letters",
        Some("tok-admin"),
        Some(json!({
            "originLetterNumber": "010/KEMENAG/2026",
            "letterDate": "2026-08-10",
            "senderName": "Kemenag",
            "subject": "Edaran Kurikulum"
        })),
    )
    .await?;
    assert_eq!(inc_201, StatusCode::CREATED);
    let incoming = inc_body["data"]["id"]
        .as_str()
        .ok_or("missing incoming id")?
        .to_owned();
    let (inc_file_ok, _) = send_multipart(
        app,
        &format!("/correspondence/incoming-letters/{incoming}/file"),
        "tok-admin",
        "surat-masuk.pdf",
        "application/pdf",
        SAMPLE_PDF,
    )
    .await?;
    assert_eq!(inc_file_ok, StatusCode::OK);

    let (disp_201, disp_body) = send_json(
        app,
        Method::POST,
        &format!("/correspondence/incoming-letters/{incoming}/dispositions"),
        Some("tok-admin"),
        Some(json!({
            "assigneeUserId": assignee_id,
            "assigneeName": "Ustadz Ahmad",
            "instruction": "Mohon ditindaklanjuti"
        })),
    )
    .await?;
    assert_eq!(disp_201, StatusCode::CREATED);
    let disposition = disp_body["data"]["id"]
        .as_str()
        .ok_or("missing disposition id")?
        .to_owned();
    Ok((incoming, disposition))
}

async fn setup_download_fixtures(
    app: &Router,
    category_id: Uuid,
    assignee_id: Uuid,
) -> Result<DownloadFixtures, Box<dyn std::error::Error>> {
    let signer = setup_signer_and_logo_fixture(app).await?;
    let outgoing = setup_issued_outgoing_fixture(app, category_id, &signer).await?;
    let (incoming, disposition) = setup_incoming_download_fixtures(app, assignee_id).await?;
    Ok(DownloadFixtures {
        signer,
        outgoing,
        incoming,
        disposition,
    })
}

async fn assert_inline_download(app: &Router, uri: &str, bearer: &str) -> TestResult {
    let resp = fetch_raw(app, uri, bearer).await?;
    assert_eq!(resp.status(), StatusCode::OK, "expected 200 for {uri}");
    assert_eq!(header_str(&resp, X_CONTENT_TYPE_OPTIONS), Some("nosniff"));
    assert_eq!(header_str(&resp, CACHE_CONTROL), Some("private, no-store"));
    assert_eq!(header_str(&resp, CONTENT_TYPE), Some("image/png"));
    assert!(
        resp.headers().get(CONTENT_DISPOSITION).is_none(),
        "inline asset {uri} must not set Content-Disposition"
    );
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    assert_eq!(bytes.as_ref(), SAMPLE_PNG);
    Ok(())
}

async fn assert_attachment_download(
    app: &Router,
    uri: &str,
    bearer: &str,
    expected_name: &str,
) -> TestResult {
    let resp = fetch_raw(app, uri, bearer).await?;
    assert_eq!(resp.status(), StatusCode::OK, "expected 200 for {uri}");
    assert_eq!(header_str(&resp, X_CONTENT_TYPE_OPTIONS), Some("nosniff"));
    assert_eq!(header_str(&resp, CACHE_CONTROL), Some("private, no-store"));
    assert_eq!(header_str(&resp, CONTENT_TYPE), Some("application/pdf"));
    let expected_disp = format!("attachment; filename=\"{expected_name}\"");
    assert_eq!(
        header_str(&resp, CONTENT_DISPOSITION),
        Some(expected_disp.as_str())
    );
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    assert_eq!(bytes.as_ref(), SAMPLE_PDF);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn binary_downloads_set_security_headers_and_content_disposition(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    let assignee_id = Uuid::new_v4();
    mount_identity(&mock, "tok-admin", Uuid::new_v4(), &["SUPER_ADMIN"], &[]).await;
    mount_identity(
        &mock,
        "tok-assignee",
        assignee_id,
        &[],
        &["correspondence-dispositions.read-own"],
    )
    .await;

    let category_id = seeded_category_id(&pool).await?;
    let app = make_app(
        pool,
        &mock.uri(),
        &mock.uri(),
        Arc::new(InMemoryStorage::default()),
    )?;
    let ids = setup_download_fixtures(&app, category_id, assignee_id).await?;

    assert_inline_download(&app, "/correspondence/settings/assets/logo", "tok-admin").await?;
    assert_inline_download(
        &app,
        &format!("/correspondence/signers/{}/signature", ids.signer),
        "tok-admin",
    )
    .await?;
    assert_inline_download(
        &app,
        &format!(
            "/correspondence/outgoing-letters/{}/snapshot-asset/logo",
            ids.outgoing
        ),
        "tok-admin",
    )
    .await?;

    assert_attachment_download(
        &app,
        &format!(
            "/correspondence/outgoing-letters/{}/archive-file",
            ids.outgoing
        ),
        "tok-admin",
        "arsip-resmi.pdf",
    )
    .await?;
    assert_attachment_download(
        &app,
        &format!("/correspondence/incoming-letters/{}/file", ids.incoming),
        "tok-admin",
        "surat-masuk.pdf",
    )
    .await?;
    assert_attachment_download(
        &app,
        &format!(
            "/correspondence/me/dispositions/{}/incoming-file",
            ids.disposition
        ),
        "tok-assignee",
        "surat-masuk.pdf",
    )
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn audit_outage_does_not_fail_committed_mutation(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(
        &mock,
        "tok-staff",
        Uuid::new_v4(),
        &[],
        &[
            "correspondence-categories.read",
            "correspondence-categories.manage",
            "correspondence-letters.read",
            "correspondence-letters.create",
        ],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(500))
        .expect(2)
        .mount(&mock)
        .await;

    let app = make_app(
        pool,
        &mock.uri(),
        &mock.uri(),
        Arc::new(InMemoryStorage::default()),
    )?;

    let (cat_201, cat_body) = send_json(
        &app,
        Method::POST,
        "/correspondence/categories",
        Some("tok-staff"),
        Some(json!({ "name": "Surat Khusus", "code": "SKhs" })),
    )
    .await?;
    assert_eq!(cat_201, StatusCode::CREATED);
    let cat_id = cat_body["data"]["id"].as_str().ok_or("missing cat id")?;

    let (letter_201, letter_body) = send_json(
        &app,
        Method::POST,
        "/correspondence/outgoing-letters",
        Some("tok-staff"),
        Some(json!({ "categoryId": cat_id, "subject": "Draft Saat Audit Down" })),
    )
    .await?;
    assert_eq!(letter_201, StatusCode::CREATED);
    let letter_id = letter_body["data"]["id"]
        .as_str()
        .ok_or("missing letter id")?;

    let (get_200, fetched) = send_json(
        &app,
        Method::GET,
        &format!("/correspondence/outgoing-letters/{letter_id}"),
        Some("tok-staff"),
        None,
    )
    .await?;
    assert_eq!(get_200, StatusCode::OK);
    assert_eq!(fetched["data"]["subject"], "Draft Saat Audit Down");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn lookups_degrade_to_200_when_upstream_services_fail(pool: PgPool) -> TestResult {
    let identity_mock = MockServer::start().await;
    mount_identity(
        &identity_mock,
        "tok-lookup",
        Uuid::new_v4(),
        &[],
        &[
            "correspondence-letters.read",
            "correspondence-dispositions.read",
        ],
    )
    .await;

    let failing_upstream = MockServer::start().await;
    for upstream_path in [
        "/academic-years/active",
        "/school-units/profile",
        "/students/directory",
        "/employees/directory",
    ] {
        Mock::given(method("GET"))
            .and(path(upstream_path))
            .respond_with(ResponseTemplate::new(500))
            .mount(&failing_upstream)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&failing_upstream)
        .await;

    let app = make_app(
        pool,
        &identity_mock.uri(),
        &failing_upstream.uri(),
        Arc::new(InMemoryStorage::default()),
    )?;

    let (ctx_200, ctx_body) = send_json(
        &app,
        Method::GET,
        "/correspondence/lookups/context",
        Some("tok-lookup"),
        None,
    )
    .await?;
    assert_eq!(ctx_200, StatusCode::OK);
    assert_eq!(ctx_body["data"]["degraded"], true);
    assert!(ctx_body["data"]["activeAcademicYearName"].is_null());
    assert!(ctx_body["data"]["schoolProfile"].is_null());

    let uri = "/correspondence/lookups/students";
    let (stu_200, stu_body) = send_json(&app, Method::GET, uri, Some("tok-lookup"), None).await?;
    assert_eq!(stu_200, StatusCode::OK);
    assert_eq!(stu_body["meta"]["degraded"], true);
    assert_eq!(stu_body["data"], json!([]));

    let (emp_200, emp_body) = send_json(
        &app,
        Method::GET,
        "/correspondence/lookups/employees",
        Some("tok-lookup"),
        None,
    )
    .await?;
    assert_eq!(emp_200, StatusCode::OK);
    assert_eq!(emp_body["meta"]["degraded"], true);
    assert_eq!(emp_body["data"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = false)]
async fn migrate_cli_runs_with_only_database_url(pool: PgPool) -> TestResult {
    let base_url = std::env::var("DATABASE_URL")?;
    let db_name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await?;
    let prefix = base_url
        .rsplit_once('/')
        .map(|(head, _)| head)
        .ok_or("invalid DATABASE_URL")?;
    let isolated_url = format!("{prefix}/{db_name}");

    let status = Command::new(env!("CARGO_BIN_EXE_correspondence-service"))
        .env_clear()
        .env("DATABASE_URL", &isolated_url)
        .arg("--migrate")
        .status()?;
    assert!(
        status.success(),
        "--migrate must succeed with only DATABASE_URL"
    );

    let seeded_categories: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM letter_categories WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    assert_eq!(seeded_categories, 12);

    let rerun = Command::new(env!("CARGO_BIN_EXE_correspondence-service"))
        .env_clear()
        .env("DATABASE_URL", &isolated_url)
        .arg("--migrate")
        .status()?;
    assert!(rerun.success(), "--migrate must be idempotent");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn openapi_document_contains_all_31_correspondence_paths_and_51_operations(
    pool: PgPool,
) -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));
    let doc_json = serde_json::to_value(&doc)?;
    let paths = doc_json["paths"]
        .as_object()
        .ok_or("OpenAPI paths missing")?;
    assert_eq!(paths.len(), 31);

    let mut operation_count = 0usize;
    for (route_path, item) in paths {
        assert!(
            route_path.starts_with("/correspondence/"),
            "unexpected OpenAPI path {route_path}"
        );
        let obj = item.as_object().ok_or("path item must be an object")?;
        for method_key in HTTP_METHODS {
            if obj.contains_key(method_key) {
                operation_count += 1;
            }
        }
    }
    assert_eq!(operation_count, 51);

    let mock = MockServer::start().await;
    let app = make_app(
        pool,
        &mock.uri(),
        &mock.uri(),
        Arc::new(InMemoryStorage::default()),
    )?;
    let (health_200, health_body) = send_json(&app, Method::GET, "/health", None, None).await?;
    assert_eq!(health_200, StatusCode::OK);
    assert_eq!(health_body["status"], "ok");
    assert_eq!(health_body["info"]["database"]["status"], "up");
    Ok(())
}
