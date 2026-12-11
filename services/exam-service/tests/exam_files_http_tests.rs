use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::{Method, Request, StatusCode, header};
use exam_service::modules::exam_files::{
    ExamFilesApi, read_exam_file, router, upload_exam_image, upload_router,
};
use exam_service::platform::academic::HttpAcademicLookup;
use exam_service::platform::assessment::HttpScorePublisher;
use exam_service::platform::hr::HttpHrLookup;
use exam_service::platform::identity::HttpIdentityDirectory;
use exam_service::platform::student::HttpStudentLookup;
use exam_service::platform::ttl_cache::TtlCache;
use exam_service::shared::upload_magic::EXAM_IMAGE_MAX_BYTES;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::{Mutex, Semaphore};
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const BOUNDARY: &str = "EXAMFILEBOUNDARY";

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
            .ok_or_else(|| AppError::not_found("missing object"))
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
        allowed_origins: vec!["https://exam.example".to_owned()],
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
        hr: Arc::new(HttpHrLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher: Arc::new(HttpScorePublisher::new(
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    })
}

fn make_app(state: ExamState) -> Router {
    let uploads = upload_router().layer(DefaultBodyLimit::max(3 * 1024 * 1024));
    Router::new()
        .merge(router())
        .merge(uploads)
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
                "identifier": "guru@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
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

async fn post_upload(
    app: &Router,
    token: Option<&str>,
    parts: &[(&str, Option<&str>, &[u8])],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder()
        .method(Method::POST)
        .uri("/exam-files")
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

fn png_sample() -> Vec<u8> {
    let mut out = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    out.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    out
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_and_download_exam_image_happy_path(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    mount_identity(
        &server,
        "tok-rw",
        user_id,
        &["exam-questions.create", "exam-questions.read"],
    )
    .await;

    let storage = Arc::new(InMemoryStorage::default());
    let state = make_state(pool, &server.uri(), storage.clone())?;
    let app = make_app(state.clone());
    let png = png_sample();

    let (status, body) =
        post_upload(&app, Some("tok-rw"), &[("file", Some("fake.jpg"), &png)]).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["statusCode"], 201);
    assert_eq!(body["data"]["mimeType"], "image/png");
    assert_eq!(body["data"]["sizeBytes"], png.len());
    let file_id_str = body["data"]["id"].as_str().ok_or("missing file id")?;
    let file_id = Uuid::parse_str(file_id_str)?;
    let expected_key = format!("exam/questions/{file_id}");
    assert!(storage.objects.lock().await.contains_key(&expected_key));

    let get_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/exam-files/{file_id}"))
        .header(header::AUTHORIZATION, "Bearer tok-rw")
        .body(Body::empty())?;
    let resp = app.oneshot(get_req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    assert_eq!(
        resp.headers()
            .get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok()),
        Some(png.len().to_string().as_str())
    );
    assert_eq!(
        resp.headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        resp.headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("private, max-age=86400")
    );
    let downloaded = to_bytes(resp.into_body(), usize::MAX).await?;
    assert_eq!(downloaded.as_ref(), png.as_slice());

    let (record, stored) = read_exam_file(&state, file_id).await?;
    assert_eq!(record.storage_key, expected_key);
    assert_eq!(stored.bytes, png);

    let direct = upload_exam_image(
        &state,
        b"RIFF\x24\x00\x00\x00WEBPVP8 ".to_vec(),
        "w.webp",
        user_id,
    )
    .await?;
    assert_eq!(direct.mime_type, "image/webp");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_and_download_reject_bad_inputs_oversize_missing_and_unauthorized(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    mount_identity(&server, "tok-create", user_id, &["exam-questions.create"]).await;
    mount_identity(&server, "tok-read", user_id, &["exam-questions.read"]).await;

    let storage = Arc::new(InMemoryStorage::default());
    let app = make_app(make_state(pool, &server.uri(), storage)?);

    let (status, _) = post_upload(&app, None, &[("file", Some("a.png"), &png_sample())]).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = post_upload(
        &app,
        Some("tok-read"),
        &[("file", Some("a.png"), &png_sample())],
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, body) = post_upload(&app, Some("tok-create"), &[("other", None, b"hi")]).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["message"], "Gambar wajib dilampirkan");

    let (status, body) = post_upload(
        &app,
        Some("tok-create"),
        &[("file", Some("kunci.png"), b"%PDF-1.7\nhello")],
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["message"], "Gambar harus JPG, PNG, atau WebP");

    let mut oversized = png_sample();
    oversized.resize(EXAM_IMAGE_MAX_BYTES + 1, 0);
    let (status, body) = post_upload(
        &app,
        Some("tok-create"),
        &[("file", Some("big.png"), &oversized)],
    )
    .await?;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(body["statusCode"], 413);

    let missing_id = Uuid::new_v4();
    let forbidden_get = Request::builder()
        .method(Method::GET)
        .uri(format!("/exam-files/{missing_id}"))
        .header(header::AUTHORIZATION, "Bearer tok-create")
        .body(Body::empty())?;
    assert_eq!(
        app.clone().oneshot(forbidden_get).await?.status(),
        StatusCode::FORBIDDEN
    );

    let not_found_get = Request::builder()
        .method(Method::GET)
        .uri(format!("/exam-files/{missing_id}"))
        .header(header::AUTHORIZATION, "Bearer tok-read")
        .body(Body::empty())?;
    let resp = app.oneshot(not_found_get).await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    Ok(())
}

#[test]
fn openapi_registers_both_exam_file_paths() {
    let doc = ExamFilesApi::openapi();
    assert!(doc.paths.paths.contains_key("/exam-files"));
    assert!(doc.paths.paths.contains_key("/exam-files/{id}"));
}
