use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::{Method, Request, StatusCode, header};
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::seb::{
    SebApi, SebProof, public_router, router, upload_router, verify_seb_proof,
};
use exam_service::shared::upload_magic::SEB_CONFIG_MAX_BYTES;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use flate2::read::GzDecoder;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tokio::sync::{Mutex, Semaphore};
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const BOUNDARY: &str = "SEBBOUNDARY";
const EXAM_ORIGIN: &str = "https://exam.example";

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

fn make_state(
    pool: PgPool,
    mock_uri: &str,
    storage: Arc<dyn ObjectStoragePort>,
) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    Ok(ExamState {
        pool,
        tz: jakarta_tz(),
        access_code_secret: "secret-at-least-thirty-two-chars!!".to_owned(),
        allowed_origins: vec![EXAM_ORIGIN.to_owned()],
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage,
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        employee: Arc::new(HttpEmployeeLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher: Arc::new(HttpScorePublisher::new(
            ServiceClient::new(http, "prov-123".to_owned(), Duration::from_secs(3)),
            mock_uri,
        )),
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    })
}

fn make_app(state: ExamState) -> Router {
    let uploads = upload_router().layer(DefaultBodyLimit::max(2 * 1024 * 1024));
    Router::new()
        .merge(router())
        .merge(uploads)
        .merge(public_router())
        .with_state(state)
}

async fn mount_identity(server: &MockServer, token: &str, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "staff@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_audit_ok(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "message": "Success",
            "data": null
        })))
        .mount(server)
        .await;
}

fn multipart_body(parts: &[(&str, Option<&str>, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, filename, data) in parts {
        out.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        if let Some(fname) = filename {
            out.extend_from_slice(
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"{fname}\"\r\n\r\n"
                )
                .as_bytes(),
            );
        } else {
            out.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
            );
        }
        out.extend_from_slice(data);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    out
}

async fn post_seb_upload(
    app: &Router,
    token: Option<&str>,
    parts: &[(&str, Option<&str>, &[u8])],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder()
        .method(Method::POST)
        .uri("/seb-configs")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        );
    if let Some(tok) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let resp = app
        .clone()
        .oneshot(req.body(Body::from(multipart_body(parts)))?)
        .await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    origin: Option<&str>,
    payload: Option<&Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    if let Some(orig) = origin {
        req = req.header(header::ORIGIN, orig);
    }
    let body = if let Some(val) = payload {
        req = req.header(header::CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(body)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let mut hex = String::with_capacity(64);
    for b in digest {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

async fn audit_actions(server: &MockServer) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let reqs = server
        .received_requests()
        .await
        .ok_or("missing wiremock requests")?;
    let mut out = Vec::new();
    for req in reqs {
        if req.url.path() == "/audit-logs" {
            out.push(serde_json::from_slice(&req.body)?);
        }
    }
    Ok(out)
}

#[sqlx::test(migrations = "./migrations")]
async fn full_seb_lifecycle_and_audit_mirror(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    mount_identity(&server, "tok-mgr", user_id, &["exam-settings.manage"]).await;
    mount_identity(&server, "tok-stu", user_id, &["exam-sessions.take"]).await;
    mount_audit_ok(&server).await;

    let storage = Arc::new(InMemoryStorage::default());
    let state = make_state(pool, &server.uri(), storage.clone())?;
    let app = make_app(state.clone());
    let upper_key = "A".repeat(64);
    let lower_key = "a".repeat(64);

    let (status, created) = post_seb_upload(
        &app,
        Some("tok-mgr"),
        &[
            ("name", None, b"Lab Komputer 1"),
            ("configKey", None, upper_key.as_bytes()),
            ("file", Some("lab.seb"), b"raw-seb-payload"),
        ],
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["data"]["configKey"], lower_key);
    assert_eq!(created["data"]["isActive"], true);
    let id = created["data"]["id"].as_str().ok_or("missing id")?;
    let expected_key = format!("seb-configs/{id}.seb");
    assert!(storage.objects.lock().await.contains_key(&expected_key));

    let (status, listed) = send_json(
        &app,
        Method::GET,
        "/seb-configs",
        Some("tok-mgr"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["data"].as_array().map(Vec::len), Some(1));

    let (status, active) = send_json(
        &app,
        Method::GET,
        "/seb-configs/active",
        Some("tok-stu"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        active["data"],
        json!([{"id": id, "name": "Lab Komputer 1"}])
    );

    let page = format!("{EXAM_ORIGIN}/my-exams/s1/token");
    let proof_hash = sha256_hex(&format!("{page}{lower_key}"));
    let (status, checked) = send_json(
        &app,
        Method::POST,
        "/seb-configs/check",
        Some("tok-mgr"),
        None,
        Some(&json!({"seb": {"configKeyHash": proof_hash.to_ascii_uppercase(), "pageUrl": format!("{page}#frag")}})),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        checked["data"],
        json!({"matched": true, "configName": "Lab Komputer 1"})
    );

    let verified = verify_seb_proof(
        &state,
        Some(&SebProof {
            config_key_hash: proof_hash,
            page_url: page,
        }),
    )
    .await?;
    assert!(verified.verified);
    assert_eq!(verified.config_name.as_deref(), Some("Lab Komputer 1"));

    let pub_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/public/seb-configs/{id}/file"))
        .body(Body::empty())?;
    let pub_resp = app.clone().oneshot(pub_req).await?;
    assert_eq!(pub_resp.status(), StatusCode::OK);
    assert_eq!(
        pub_resp
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/seb")
    );
    assert_eq!(
        pub_resp
            .headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        pub_resp
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        to_bytes(pub_resp.into_body(), usize::MAX).await?.as_ref(),
        b"raw-seb-payload"
    );

    let (status, updated) = send_json(
        &app,
        Method::PATCH,
        &format!("/seb-configs/{id}"),
        Some("tok-mgr"),
        None,
        Some(&json!({"name": "Lab Lama", "isActive": false})),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["data"]["name"], "Lab Lama");
    assert_eq!(updated["data"]["isActive"], false);

    let inactive_pub = Request::builder()
        .method(Method::GET)
        .uri(format!("/public/seb-configs/{id}/file"))
        .body(Body::empty())?;
    assert_eq!(
        app.clone().oneshot(inactive_pub).await?.status(),
        StatusCode::NOT_FOUND
    );

    let (status, deleted) = send_json(
        &app,
        Method::DELETE,
        &format!("/seb-configs/{id}"),
        Some("tok-mgr"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(deleted, Value::Null);
    assert!(!storage.objects.lock().await.contains_key(&expected_key));

    let audits = audit_actions(&server).await?;
    let actions: Vec<&str> = audits.iter().filter_map(|v| v["action"].as_str()).collect();
    assert_eq!(
        actions,
        vec![
            "exam-settings.create-seb-config",
            "exam-settings.update-seb-config",
            "exam-settings.delete-seb-config"
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn generate_validates_origin_builds_double_gzip_and_audits_without_secret(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    mount_identity(&server, "tok-mgr", user_id, &["exam-settings.manage"]).await;
    mount_audit_ok(&server).await;

    let storage = Arc::new(InMemoryStorage::default());
    let app = make_app(make_state(pool, &server.uri(), storage.clone())?);

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/seb-configs/generate",
        Some("tok-mgr"),
        Some("https://evil.example"),
        Some(&json!({"name": "Bad Origin"})),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "CONFIG_ORIGIN_NOT_ALLOWED");

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/seb-configs/generate",
        Some("tok-mgr"),
        Some(EXAM_ORIGIN),
        Some(&json!({"name": "Short Pw", "quitPassword": "12345"})),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, generated) = send_json(
        &app,
        Method::POST,
        "/seb-configs/generate",
        Some("tok-mgr"),
        Some(EXAM_ORIGIN),
        Some(&json!({"name": "Ujian Sekolah", "quitPassword": "rahasia123"})),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        generated["data"]["configKey"],
        "412c9e5caeac63b7c3a27bb4373c9d1077d0bb22dd2c8495e360d380a3b0d047"
    );
    let id = generated["data"]["id"].as_str().ok_or("missing id")?;
    let stored = storage
        .objects
        .lock()
        .await
        .get(&format!("seb-configs/{id}.seb"))
        .cloned()
        .ok_or("missing generated seb file")?;
    let mut outer = Vec::new();
    GzDecoder::new(stored.bytes.as_slice()).read_to_end(&mut outer)?;
    assert!(outer.starts_with(b"plnd"));
    let mut xml = String::new();
    GzDecoder::new(&outer[4..]).read_to_string(&mut xml)?;
    assert!(xml.contains("<key>startURL</key><string>https://exam.example/my-exams</string>"));
    assert!(!xml.contains("rahasia123"));

    let (dup_status, _) = send_json(
        &app,
        Method::POST,
        "/seb-configs/generate",
        Some("tok-mgr"),
        Some(EXAM_ORIGIN),
        Some(&json!({"name": "Duplicate", "quitPassword": "rahasia123"})),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);

    let audits = audit_actions(&server).await?;
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0]["action"], "exam-settings.generate-seb-config");
    assert!(!audits[0].to_string().contains("rahasia123"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_permissions_validation_limits_and_audit_outage_resilience(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    mount_identity(&server, "tok-mgr", user_id, &["exam-settings.manage"]).await;
    mount_identity(&server, "tok-stu", user_id, &["exam-sessions.take"]).await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let storage = Arc::new(InMemoryStorage::default());
    let app = make_app(make_state(pool, &server.uri(), storage)?);
    let key = "c".repeat(64);

    assert_eq!(
        send_json(&app, Method::GET, "/seb-configs", None, None, None)
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send_json(
            &app,
            Method::GET,
            "/seb-configs",
            Some("tok-stu"),
            None,
            None
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send_json(
            &app,
            Method::GET,
            "/seb-configs/active",
            Some("tok-mgr"),
            None,
            None,
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let (status, _) = post_seb_upload(
        &app,
        Some("tok-mgr"),
        &[
            ("name", None, b"Lab"),
            ("configKey", None, b"bad"),
            ("file", Some("lab.seb"), b"x"),
        ],
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = post_seb_upload(
        &app,
        Some("tok-mgr"),
        &[
            ("name", None, b"Lab"),
            ("configKey", None, key.as_bytes()),
            ("file", Some("lab.txt"), b"x"),
        ],
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let big = vec![1u8; SEB_CONFIG_MAX_BYTES + 1];
    let (status, _) = post_seb_upload(
        &app,
        Some("tok-mgr"),
        &[
            ("name", None, b"Lab"),
            ("configKey", None, key.as_bytes()),
            ("file", Some("lab.seb"), &big),
        ],
    )
    .await?;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    let (status, _) = post_seb_upload(
        &app,
        Some("tok-mgr"),
        &[
            ("name", None, b"Audit Down Still Ok"),
            ("configKey", None, key.as_bytes()),
            ("file", Some("lab.seb"), b"x"),
        ],
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _) = post_seb_upload(
        &app,
        Some("tok-mgr"),
        &[
            ("name", None, b"Dup Key"),
            ("configKey", None, key.as_bytes()),
            ("file", Some("lab.seb"), b"x"),
        ],
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, empty_check) = send_json(
        &app,
        Method::POST,
        "/seb-configs/check",
        Some("tok-mgr"),
        None,
        Some(&json!({})),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        empty_check["data"],
        json!({"matched": false, "configName": null})
    );

    let unknown = Uuid::new_v4();
    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            &format!("/seb-configs/{unknown}"),
            Some("tok-mgr"),
            None,
            Some(&json!({"isActive": false})),
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send_json(
            &app,
            Method::DELETE,
            &format!("/seb-configs/{unknown}"),
            Some("tok-mgr"),
            None,
            None,
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn check_rejects_malformed_proof_and_missing_file_or_unknown_public_returns_errors(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    mount_identity(
        &server,
        "tok-mgr",
        Uuid::new_v4(),
        &["exam-settings.manage"],
    )
    .await;
    let storage = Arc::new(InMemoryStorage::default());
    let app = make_app(make_state(pool, &server.uri(), storage)?);

    let (status, body) =
        post_seb_upload(&app, Some("tok-mgr"), &[("name", None, b"No File")]).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "EMPTY_FILE");

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/seb-configs/check",
        Some("tok-mgr"),
        None,
        Some(&json!({"seb": {"configKeyHash": "not-64-hex", "pageUrl": "https://exam.example/a"}})),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, wrong_origin) = send_json(
        &app,
        Method::POST,
        "/seb-configs/check",
        Some("tok-mgr"),
        None,
        Some(
            &json!({"seb": {"configKeyHash": "a".repeat(64), "pageUrl": "https://evil.example/a"}}),
        ),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        wrong_origin["data"],
        json!({"matched": false, "configName": null})
    );

    let unknown_pub = Request::builder()
        .method(Method::GET)
        .uri(format!("/public/seb-configs/{}/file", Uuid::new_v4()))
        .body(Body::empty())?;
    assert_eq!(
        app.oneshot(unknown_pub).await?.status(),
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[test]
fn openapi_registers_all_eight_seb_operations() {
    let doc = SebApi::openapi();
    for route in [
        "/seb-configs",
        "/seb-configs/active",
        "/seb-configs/check",
        "/seb-configs/generate",
        "/seb-configs/{id}",
        "/public/seb-configs/{id}/file",
    ] {
        assert!(doc.paths.paths.contains_key(route), "missing {route}");
    }
}
