use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, LOCATION};
use axum::http::{Method, Request, StatusCode};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;

use portal_service::app::build_router;
use portal_service::config::PortalConfig;
use portal_service::modules::files::{
    assert_active_file_tx, assert_active_image_files_tx, find_active_file_by_id, upload_portal_file,
};
use portal_service::modules::media::{
    MediaOwnerColumn, SyncMediaUsageCommand, find_file_references_tx, replace_usages_tx,
};
use portal_service::platform::profile_lookup::{HttpProfileLookup, ProfileLookupPort};
use portal_service::platform::school_snapshot::{HttpSchoolSnapshot, SchoolSnapshotPort};
use portal_service::shared::public_cache::PublicCache;
use portal_service::shared::upload::{MAX_UPLOAD_BODY_BYTES, MAX_UPLOAD_BYTES};
use portal_service::shared::visibility::AppKey;
use portal_service::state::{PortalState, S3PresignConfig};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SAMPLE_JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46];
const SAMPLE_PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
const SAMPLE_PDF: &[u8] = b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n%%EOF\n";

struct FakeIdentity {
    tokens: HashMap<String, Identity>,
}

impl FakeIdentity {
    fn new(user_id: Uuid) -> Self {
        let mut tokens = HashMap::new();
        tokens.insert(
            "tok-files".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                identifier: "admin1".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: vec![
                    "files.create".to_owned(),
                    "files.read".to_owned(),
                    "files.delete".to_owned(),
                    "portal-posts.read".to_owned(),
                    "portal-posts.create".to_owned(),
                    "portal-albums.create".to_owned(),
                    "portal-albums.update".to_owned(),
                    "portal-settings.update".to_owned(),
                ],
            },
        );
        tokens.insert(
            "tok-none".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                identifier: "viewer".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: Vec::new(),
            },
        );
        Self { tokens }
    }
}

#[async_trait]
impl IdentityPort for FakeIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(self.tokens.get(access_token).cloned())
    }
}

struct NoopAudit;

#[async_trait]
impl AuditLogClient for NoopAudit {
    async fn create(&self, _entry: AuditLogEntry) -> Result<(), AppError> {
        Ok(())
    }
}

#[derive(Default)]
struct InMemoryStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
    deleted_keys: Mutex<Vec<String>>,
}

impl InMemoryStorage {
    fn contains(&self, key: &str) -> bool {
        self.objects
            .lock()
            .is_ok_and(|guard| guard.contains_key(key))
    }

    fn was_deleted(&self, key: &str) -> bool {
        self.deleted_keys
            .lock()
            .is_ok_and(|guard| guard.iter().any(|k| k == key))
    }
}

#[async_trait]
impl ObjectStoragePort for InMemoryStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        let mut guard = self
            .objects
            .lock()
            .map_err(|_| AppError::internal("storage lock poisoned"))?;
        guard.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        let guard = self
            .objects
            .lock()
            .map_err(|_| AppError::internal("storage lock poisoned"))?;
        guard
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("missing object"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        let mut guard = self
            .objects
            .lock()
            .map_err(|_| AppError::internal("storage lock poisoned"))?;
        guard.remove(key);
        drop(guard);
        let mut deleted = self
            .deleted_keys
            .lock()
            .map_err(|_| AppError::internal("storage lock poisoned"))?;
        deleted.push(key.to_owned());
        Ok(())
    }
}

fn build_state(
    pool: PgPool,
    storage: Arc<InMemoryStorage>,
    user_id: Uuid,
) -> Result<PortalState, Box<dyn std::error::Error>> {
    let env = HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://u:p@localhost:5432/portal".to_owned(),
        ),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:4100".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN", "prov-tok".to_owned()),
        ("S3_ENDPOINT", "http://127.0.0.1:9000".to_owned()),
        ("S3_PUBLIC_ENDPOINT", "https://cdn.mts241.sch.id".to_owned()),
        ("S3_BUCKET", "portal-bucket".to_owned()),
        ("S3_ACCESS_KEY_ID", "ak-test".to_owned()),
        ("S3_SECRET_ACCESS_KEY", "sk-test".to_owned()),
    ]);
    let cfg = PortalConfig::from_env_with(|k| env.get(k).cloned())?;
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        "prov-tok".to_owned(),
        Duration::from_secs(3),
    );
    let profile_lookup: Arc<dyn ProfileLookupPort> = Arc::new(HttpProfileLookup::new(
        client.clone(),
        cfg.platform.identity_service_url.clone(),
        cfg.profile_lookup_cache_ttl,
        cfg.profile_lookup_cache_max_entries,
    ));
    let school_snapshot: Arc<dyn SchoolSnapshotPort> = Arc::new(HttpSchoolSnapshot::new(
        client,
        cfg.platform.identity_service_url.clone(),
        None,
        None,
        None,
        Arc::clone(&profile_lookup),
        cfg.school_snapshot_cache_ttl,
    ));
    Ok(PortalState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(FakeIdentity::new(user_id)),
        audit_log: Arc::new(NoopAudit),
        storage,
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup,
        school_snapshot,
        public_cache: PublicCache::new(cfg.portal_public_cache_ttl, 512),
        portal_base_url: cfg.portal_base_url,
        portal_dist_path: cfg.portal_dist_path,
        cache_html: cfg.portal_cache_html,
    })
}

fn multipart_payload(filename: &str, content_type: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let boundary = "PORTALTESTBOUNDARY";
    let mut body = Vec::new();
    let header = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
    );
    body.extend_from_slice(header.as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

async fn send_req(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(builder.body(Body::empty())?).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), 256 * 1024).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, json))
}

async fn send_upload(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (ctype, body) = multipart_payload(filename, content_type, bytes);
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(CONTENT_TYPE, ctype)
        .header(CONTENT_LENGTH, body.len());
    if let Some(tok) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(builder.body(Body::from(body))?).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), 256 * 1024).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, json))
}

fn assert_presigned_url(raw: &str, storage_key: &str) {
    assert!(raw.starts_with("https://cdn.mts241.sch.id/portal-bucket/"));
    assert!(raw.contains(storage_key));
    assert!(raw.contains("X-Amz-Algorithm=AWS4-HMAC-SHA256"));
    assert!(raw.contains("X-Amz-Signature="));
}

async fn assert_auth_and_permission_guards(app: &Router) -> TestResult {
    let random_id = Uuid::new_v4();
    for (method, uri) in [
        (Method::GET, "/files".to_owned()),
        (Method::DELETE, format!("/files/{random_id}")),
        (Method::GET, "/portal/media".to_owned()),
        (Method::GET, format!("/portal/media/{random_id}/usage")),
    ] {
        let (s401, _) = send_req(app, method.clone(), &uri, None).await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED);
        let (s403, _) = send_req(app, method, &uri, Some("tok-none")).await?;
        assert_eq!(s403, StatusCode::FORBIDDEN);
    }
    let (up401, _) = send_upload(
        app,
        "/files/upload?appKey=PORTAL",
        None,
        "a.jpg",
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    assert_eq!(up401, StatusCode::UNAUTHORIZED);
    let (up403, _) = send_upload(
        app,
        "/files/upload?appKey=PORTAL",
        Some("tok-none"),
        "a.jpg",
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    assert_eq!(up403, StatusCode::FORBIDDEN);
    let (up403_plain, _) = send_req(
        app,
        Method::POST,
        "/files/upload?appKey=PORTAL",
        Some("tok-none"),
    )
    .await?;
    assert_eq!(up403_plain, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_list_and_delete_file_lifecycle_and_permissions(pool: PgPool) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), Arc::clone(&storage), user_id)?;
    let app = build_router(state);

    assert_auth_and_permission_guards(&app).await?;

    let (st_jpg, jpg_body) = send_upload(
        &app,
        "/files/upload?appKey=PORTAL",
        Some("tok-files"),
        "banner sekolah.jpg",
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    assert_eq!(st_jpg, StatusCode::CREATED);
    assert_eq!(jpg_body["statusCode"], 201);
    let jpg_data = &jpg_body["data"];
    let jpg_id = Uuid::parse_str(jpg_data["id"].as_str().ok_or("missing jpg id")?)?;
    let jpg_key = jpg_data["storageKey"].as_str().ok_or("missing key")?;
    assert!(jpg_key.starts_with("portal/files/Umum/"));
    assert_eq!(jpg_data["mimeType"], "image/jpeg");
    assert_eq!(jpg_data["sizeBytes"], SAMPLE_JPEG.len());
    assert_eq!(jpg_data["uploadedBy"], user_id.to_string());
    assert_presigned_url(jpg_data["url"].as_str().ok_or("missing url")?, jpg_key);
    assert!(storage.contains(jpg_key));

    let cat_id: Uuid = sqlx::query_scalar(
        "INSERT INTO file_categories (code, name) VALUES ('DOC', 'Dokumen / Resmi') RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let (st_pdf, pdf_body) = send_upload(
        &app,
        &format!("/files/upload?appKey=PORTAL&categoryId={cat_id}"),
        Some("tok-files"),
        "sk.pdf",
        "application/pdf",
        SAMPLE_PDF,
    )
    .await?;
    assert_eq!(st_pdf, StatusCode::CREATED);
    assert_eq!(pdf_body["data"]["categoryId"], cat_id.to_string());
    assert_eq!(pdf_body["data"]["mimeType"], "application/pdf");
    let pdf_key = pdf_body["data"]["storageKey"]
        .as_str()
        .ok_or("missing pdf key")?;
    assert!(pdf_key.starts_with("portal/files/Dokumen_Resmi/"));

    let unknown_cat = Uuid::new_v4();
    let (st_unk, unk_body) = send_upload(
        &app,
        &format!("/files/upload?appKey=PORTAL&categoryId={unknown_cat}"),
        Some("tok-files"),
        "fallback.png",
        "image/png",
        SAMPLE_PNG,
    )
    .await?;
    assert_eq!(st_unk, StatusCode::CREATED);
    assert!(unk_body["data"]["categoryId"].is_null());
    assert!(
        unk_body["data"]["storageKey"]
            .as_str()
            .ok_or("missing key")?
            .starts_with("portal/files/Umum/")
    );

    let (st_list, list_body) = send_req(&app, Method::GET, "/files", Some("tok-files")).await?;
    assert_eq!(st_list, StatusCode::OK);
    let items = list_body["data"].as_array().ok_or("missing files array")?;
    assert_eq!(items.len(), 3);
    assert_presigned_url(
        items[0]["url"].as_str().ok_or("missing list url")?,
        items[0]["storageKey"].as_str().ok_or("missing list key")?,
    );

    let (st_del, _) = send_req(
        &app,
        Method::DELETE,
        &format!("/files/{jpg_id}"),
        Some("tok-files"),
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    assert!(storage.was_deleted(jpg_key));
    assert!(find_active_file_by_id(&pool, jpg_id).await?.is_none());

    let (st_del_again, _) = send_req(
        &app,
        Method::DELETE,
        &format!("/files/{jpg_id}"),
        Some("tok-files"),
    )
    .await?;
    assert_eq!(st_del_again, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_rejects_spoofed_file_and_enforces_5mb_payload_and_6mb_body_limit(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), storage, user_id)?;
    let app = build_router(state.clone());

    let (spoof_st, spoof_body) = send_upload(
        &app,
        "/files/upload?appKey=PORTAL",
        Some("tok-files"),
        "fake.jpg",
        "image/jpeg",
        b"<html><script>alert(1)</script></html>",
    )
    .await?;
    assert_eq!(spoof_st, StatusCode::BAD_REQUEST);
    assert_eq!(spoof_body["code"], "INVALID_FILE_TYPE");

    let mut over_5mb = SAMPLE_JPEG.to_vec();
    over_5mb.resize(MAX_UPLOAD_BYTES + 1, 0);
    let (st_5mb, body_5mb) = send_upload(
        &app,
        "/files/upload?appKey=PORTAL",
        Some("tok-files"),
        "over5.jpg",
        "image/jpeg",
        &over_5mb,
    )
    .await?;
    assert_eq!(st_5mb, StatusCode::BAD_REQUEST);
    assert_eq!(body_5mb["code"], "FILE_TOO_LARGE");

    let mut over_6mb = SAMPLE_JPEG.to_vec();
    over_6mb.resize(MAX_UPLOAD_BODY_BYTES + 1024, 0);
    let (st_6mb, _) = send_upload(
        &app,
        "/files/upload?appKey=PORTAL",
        Some("tok-files"),
        "over6.jpg",
        "image/jpeg",
        &over_6mb,
    )
    .await?;
    assert_eq!(st_6mb, StatusCode::PAYLOAD_TOO_LARGE);

    let pdf_err = upload_portal_file(
        &state,
        "doc.pdf",
        SAMPLE_PDF.to_vec(),
        AppKey::Portal,
        None,
        Some(user_id),
        false,
    )
    .await
    .err()
    .ok_or("expected pdf rejection")?;
    assert_eq!(pdf_err.status_code(), StatusCode::BAD_REQUEST);

    let pdf_dto = upload_portal_file(
        &state,
        "doc.pdf",
        SAMPLE_PDF.to_vec(),
        AppKey::Portal,
        None,
        Some(user_id),
        true,
    )
    .await?;
    let img_dto = upload_portal_file(
        &state,
        "img.png",
        SAMPLE_PNG.to_vec(),
        AppKey::Portal,
        None,
        Some(user_id),
        false,
    )
    .await?;
    let mut tx = pool.begin().await?;
    assert_active_file_tx(&mut tx, pdf_dto.id).await?;
    assert_active_image_files_tx(&mut tx, &[img_dto.id]).await?;
    assert_eq!(
        assert_active_image_files_tx(&mut tx, &[pdf_dto.id])
            .await
            .err()
            .ok_or("expected image-only error for pdf")?
            .status_code(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        assert_active_file_tx(&mut tx, Uuid::new_v4())
            .await
            .err()
            .ok_or("expected invalid file error")?
            .status_code(),
        StatusCode::BAD_REQUEST
    );
    tx.rollback().await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn portal_media_library_matches_portal_prefix_without_leading_slash(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let state = build_state(pool.clone(), storage, Uuid::new_v4())?;
    let app = build_router(state);

    let (s_portal, portal_body) = send_upload(
        &app,
        "/files/upload?appKey=PORTAL",
        Some("tok-files"),
        "portal-img.jpg",
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    assert_eq!(s_portal, StatusCode::CREATED);
    let portal_id = portal_body["data"]["id"]
        .as_str()
        .ok_or("missing portal file id")?;
    let portal_key = portal_body["data"]["storageKey"]
        .as_str()
        .ok_or("missing portal storage key")?;

    let (s_admin, admin_body) = send_upload(
        &app,
        "/files/upload?appKey=ADMIN",
        Some("tok-files"),
        "admin-img.jpg",
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    assert_eq!(s_admin, StatusCode::CREATED);
    let admin_id = admin_body["data"]["id"]
        .as_str()
        .ok_or("missing admin file id")?;

    let legacy_id: Uuid = sqlx::query_scalar(
        "INSERT INTO files (filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ('old.png', 'old.png', 'image/png', 8, '/portal/files/legacy/old.png')
         RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    let (s_media, media_body) =
        send_req(&app, Method::GET, "/portal/media", Some("tok-files")).await?;
    assert_eq!(s_media, StatusCode::OK);
    let items = media_body["data"].as_array().ok_or("missing media array")?;
    let ids: Vec<&str> = items
        .iter()
        .filter_map(|item| item["id"].as_str())
        .collect();
    assert!(ids.contains(&portal_id));
    assert!(ids.contains(&legacy_id.to_string().as_str()));
    assert!(!ids.contains(&admin_id));

    let portal_item = items
        .iter()
        .find(|item| item["id"] == portal_id)
        .ok_or("missing portal media item")?;
    assert_eq!(
        portal_item["publicUrl"],
        format!("/portal/public/media/{portal_id}")
    );
    assert_presigned_url(
        portal_item["previewUrl"]
            .as_str()
            .ok_or("missing previewUrl")?,
        portal_key,
    );
    Ok(())
}

async fn upload_fixture_file(pool: &PgPool, label: &str) -> Result<Uuid, sqlx::Error> {
    let key = format!("portal/files/Umum/{}-{label}.jpg", Uuid::new_v4());
    sqlx::query_scalar(
        "INSERT INTO files (filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $1, 'image/jpeg', 10, $2)
         RETURNING id",
    )
    .bind(format!("{label}.jpg"))
    .bind(key)
    .fetch_one(pool)
    .await
}

async fn assert_public_media_404(app: &Router, file_id: Uuid) -> TestResult {
    for uri in [
        format!("/portal/public/media/{file_id}"),
        format!("/portal/public/media/{file_id}?variant=preview"),
    ] {
        let resp = app
            .clone()
            .oneshot(Request::get(&uri).body(Body::empty())?)
            .await?;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }
    Ok(())
}

async fn assert_public_media_302(app: &Router, file_id: Uuid) -> TestResult {
    for uri in [
        format!("/portal/public/media/{file_id}"),
        format!("/portal/public/media/{file_id}?variant=preview"),
    ] {
        let resp = app
            .clone()
            .oneshot(Request::get(&uri).body(Body::empty())?)
            .await?;
        assert_eq!(resp.status(), StatusCode::FOUND);
        assert_eq!(
            resp.headers()
                .get(CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-store")
        );
        let location = resp
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .ok_or("missing Location header")?;
        assert!(location.contains("X-Amz-Signature="));
    }
    Ok(())
}

async fn assert_usage_and_delete_blocked(
    app: &Router,
    file_id: Uuid,
    expected_reachable: bool,
    expected_owner_type: &str,
    expected_label: &str,
) -> TestResult {
    let (st_u, body_u) = send_req(
        app,
        Method::GET,
        &format!("/portal/media/{file_id}/usage"),
        Some("tok-files"),
    )
    .await?;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(body_u["data"]["fileId"], file_id.to_string());
    assert_eq!(body_u["data"]["isPubliclyReachable"], expected_reachable);
    let used_by = body_u["data"]["usedBy"]
        .as_array()
        .ok_or("missing usedBy")?;
    assert!(
        used_by
            .iter()
            .any(|item| item["ownerType"] == expected_owner_type
                && item["isPublic"] == expected_reachable)
    );

    let (st_d, body_d) = send_req(
        app,
        Method::DELETE,
        &format!("/files/{file_id}"),
        Some("tok-files"),
    )
    .await?;
    assert_eq!(st_d, StatusCode::CONFLICT);
    assert_eq!(body_d["code"], "FILE_IN_USE");
    let refs = body_d["references"]
        .as_array()
        .ok_or("missing references")?;
    assert!(
        refs.iter()
            .any(|r| r["label"] == expected_label && r["isPublic"] == expected_reachable)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn public_media_authorizes_all_five_owners_and_blocks_delete_when_in_use(
    pool: PgPool,
) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let author_id = Uuid::new_v4();
    let state = build_state(pool.clone(), storage, author_id)?;
    let app = build_router(state);

    let unknown_id = Uuid::new_v4();
    assert_public_media_404(&app, unknown_id).await?;
    let (unk_u, _) = send_req(
        &app,
        Method::GET,
        &format!("/portal/media/{unknown_id}/usage"),
        Some("tok-files"),
    )
    .await?;
    assert_eq!(unk_u, StatusCode::NOT_FOUND);

    let post_file = upload_fixture_file(&pool, "post").await?;
    let post_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_posts (type, title, slug, summary, body, status, author_id)
         VALUES ('BERITA', 'Berita Uji', 'berita-uji', 'Ringkas', '<p>Isi</p>', 'DRAFT', $1)
         RETURNING id",
    )
    .bind(author_id)
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO portal_media_usages (file_id, kind, post_id) VALUES ($1, 'COVER', $2)",
    )
    .bind(post_file)
    .bind(post_id)
    .execute(&pool)
    .await?;
    assert_public_media_404(&app, post_file).await?;
    assert_usage_and_delete_blocked(&app, post_file, false, "post", "Konten \"Berita Uji\"")
        .await?;

    sqlx::query("UPDATE portal_posts SET status = 'PUBLISHED', published_at = $2 WHERE id = $1")
        .bind(post_id)
        .bind(jiff_sqlx::Timestamp::from(
            Timestamp::now() - SignedDuration::from_mins(5),
        ))
        .execute(&pool)
        .await?;
    assert_public_media_302(&app, post_file).await?;
    assert_usage_and_delete_blocked(&app, post_file, true, "post", "Konten \"Berita Uji\"").await?;

    sqlx::query("UPDATE portal_posts SET deleted_at = NOW() WHERE id = $1")
        .bind(post_id)
        .execute(&pool)
        .await?;
    assert_public_media_404(&app, post_file).await?;
    assert_usage_and_delete_blocked(&app, post_file, false, "post", "Konten \"Berita Uji\"")
        .await?;

    verify_agenda_album_page_and_profile_owners(&pool, &app, author_id).await
}

async fn verify_agenda_owner(pool: &PgPool, app: &Router, author_id: Uuid) -> TestResult {
    let now = Timestamp::now();
    let agenda_file = upload_fixture_file(pool, "agenda").await?;
    let agenda_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_agenda_entries
         (title, slug, description, start_time, end_time, location, status, published_at, author_id)
         VALUES ('Rapat', 'rapat', 'Desc', $1, $2, 'Aula', 'SCHEDULED', $3, $4)
         RETURNING id",
    )
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(2),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(4),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(1),
    ))
    .bind(author_id)
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO portal_media_usages (file_id, kind, agenda_id) VALUES ($1, 'COVER', $2)",
    )
    .bind(agenda_file)
    .bind(agenda_id)
    .execute(pool)
    .await?;
    assert_public_media_404(app, agenda_file).await?;
    sqlx::query("UPDATE portal_agenda_entries SET published_at = $2 WHERE id = $1")
        .bind(agenda_id)
        .bind(jiff_sqlx::Timestamp::from(
            now - SignedDuration::from_mins(1),
        ))
        .execute(pool)
        .await?;
    assert_public_media_302(app, agenda_file).await?;
    assert_usage_and_delete_blocked(app, agenda_file, true, "agenda", "Agenda \"Rapat\"").await
}

async fn verify_album_owner(pool: &PgPool, app: &Router, author_id: Uuid) -> TestResult {
    let now = Timestamp::now();
    let album_file = upload_fixture_file(pool, "album").await?;
    let album_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_gallery_albums
         (title, slug, event_date, status, published_at, author_id)
         VALUES ('Album Uji', 'album-uji', CURRENT_DATE, 'PUBLISHED', $1, $2)
         RETURNING id",
    )
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_mins(1),
    ))
    .bind(author_id)
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO portal_media_usages (file_id, kind, album_id) VALUES ($1, 'ALBUM_PHOTO', $2)",
    )
    .bind(album_file)
    .bind(album_id)
    .execute(pool)
    .await?;
    assert_public_media_302(app, album_file).await?;
    assert_usage_and_delete_blocked(app, album_file, true, "album", "Album \"Album Uji\"").await
}

async fn verify_page_owner(pool: &PgPool, app: &Router, author_id: Uuid) -> TestResult {
    let now = Timestamp::now();
    let page_file = upload_fixture_file(pool, "page").await?;
    let page_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_pages (title, slug, body, status, published_at, author_id)
         VALUES ('Profil', 'profil', '<p>Hi</p>', 'ARCHIVED', $1, $2)
         RETURNING id",
    )
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_mins(1),
    ))
    .bind(author_id)
    .fetch_one(pool)
    .await?;
    sqlx::query("INSERT INTO portal_media_usages (file_id, kind, page_id) VALUES ($1, 'BODY', $2)")
        .bind(page_file)
        .bind(page_id)
        .execute(pool)
        .await?;
    assert_public_media_404(app, page_file).await?;
    sqlx::query("UPDATE portal_pages SET status = 'PUBLISHED' WHERE id = $1")
        .bind(page_id)
        .execute(pool)
        .await?;
    assert_public_media_302(app, page_file).await?;
    assert_usage_and_delete_blocked(app, page_file, true, "page", "Halaman \"Profil\"").await
}

async fn verify_agenda_album_page_and_profile_owners(
    pool: &PgPool,
    app: &Router,
    author_id: Uuid,
) -> TestResult {
    verify_agenda_owner(pool, app, author_id).await?;
    verify_album_owner(pool, app, author_id).await?;
    verify_page_owner(pool, app, author_id).await?;
    verify_profile_published_and_draft_protection(pool, app).await
}

async fn assert_draft_profile_conflict(
    pool: &PgPool,
    app: &Router,
    draft_profile_file: Uuid,
) -> TestResult {
    assert_public_media_404(app, draft_profile_file).await?;
    let (st_draft_del, body_draft_del) = send_req(
        app,
        Method::DELETE,
        &format!("/files/{draft_profile_file}"),
        Some("tok-files"),
    )
    .await?;
    assert_eq!(st_draft_del, StatusCode::CONFLICT);
    assert_eq!(body_draft_del["code"], "FILE_IN_USE");
    assert_eq!(
        body_draft_del["references"][0]["label"],
        "Draf Profil Madrasah"
    );
    assert_eq!(body_draft_del["references"][0]["isPublic"], false);
    let mut tx = pool.begin().await?;
    let refs = find_file_references_tx(&mut tx, draft_profile_file, Timestamp::now()).await?;
    tx.rollback().await?;
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].label, "Draf Profil Madrasah");
    assert!(!refs[0].is_public);
    Ok(())
}

async fn verify_profile_published_and_draft_protection(pool: &PgPool, app: &Router) -> TestResult {
    let pub_profile_file = upload_fixture_file(pool, "profile-pub").await?;
    let draft_profile_file = upload_fixture_file(pool, "profile-draft").await?;
    let profile_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_school_profiles (key, published, draft)
         VALUES ('default', $1, $2)
         RETURNING id",
    )
    .bind(json!({ "hero": { "slides": [{ "fileId": pub_profile_file }] } }))
    .bind(json!({ "about": { "principalPhotoFileId": draft_profile_file } }))
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO portal_media_usages (file_id, kind, profile_id) VALUES ($1, 'PROFILE', $2)",
    )
    .bind(pub_profile_file)
    .bind(profile_id)
    .execute(pool)
    .await?;

    assert_public_media_302(app, pub_profile_file).await?;
    assert_usage_and_delete_blocked(app, pub_profile_file, true, "profile", "Profil Madrasah")
        .await?;
    assert_draft_profile_conflict(pool, app, draft_profile_file).await
}

#[sqlx::test(migrations = "./migrations")]
async fn replace_usages_tx_ignores_dangling_or_deleted_body_media_uuids(
    pool: PgPool,
) -> TestResult {
    let author_id = Uuid::new_v4();
    let cover_id = upload_fixture_file(&pool, "cover").await?;
    let att_id = upload_fixture_file(&pool, "att").await?;
    let body_ok = upload_fixture_file(&pool, "body-ok").await?;
    let body_deleted = upload_fixture_file(&pool, "body-del").await?;
    sqlx::query("UPDATE files SET deleted_at = NOW() WHERE id = $1")
        .bind(body_deleted)
        .execute(&pool)
        .await?;
    let dangling_id = Uuid::new_v4();

    let post_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_posts (type, title, slug, summary, body, author_id)
         VALUES ('PENGUMUMAN', 'Uji Media', 'uji-media', 'Ringkas', '<p>x</p>', $1)
         RETURNING id",
    )
    .bind(author_id)
    .fetch_one(&pool)
    .await?;

    let html = format!(
        r#"<p><img src="/portal/public/media/{body_ok}"><img src="/portal/public/media/{body_deleted}"><img src="/portal/public/media/{dangling_id}"></p>"#
    );
    let mut tx = pool.begin().await?;
    replace_usages_tx(
        &mut tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::PostId,
            owner_id: post_id,
            body: Some(html),
            cover_file_id: Some(cover_id),
            attachment_file_id: Some(att_id),
            album_photo_file_ids: Vec::new(),
            profile_file_ids: Vec::new(),
        },
    )
    .await?;
    tx.commit().await?;

    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT file_id, kind FROM portal_media_usages WHERE post_id = $1 ORDER BY kind, file_id",
    )
    .bind(post_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(rows.len(), 3);
    assert!(rows.contains(&(att_id, "ATTACHMENT".to_owned())));
    assert!(rows.contains(&(body_ok, "BODY".to_owned())));
    assert!(rows.contains(&(cover_id, "COVER".to_owned())));

    let mut clear_tx = pool.begin().await?;
    replace_usages_tx(
        &mut clear_tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::PostId,
            owner_id: post_id,
            body: None,
            cover_file_id: None,
            attachment_file_id: None,
            album_photo_file_ids: Vec::new(),
            profile_file_ids: Vec::new(),
        },
    )
    .await?;
    clear_tx.commit().await?;

    let remaining: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM portal_media_usages WHERE post_id = $1")
            .bind(post_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(remaining, 0);
    verify_album_and_profile_usage_sync(&pool, author_id, cover_id, body_ok).await
}

async fn verify_album_and_profile_usage_sync(
    pool: &PgPool,
    author_id: Uuid,
    file_a: Uuid,
    file_b: Uuid,
) -> TestResult {
    let album_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_gallery_albums (title, slug, event_date, author_id)
         VALUES ('Album Sync', 'album-sync', CURRENT_DATE, $1)
         RETURNING id",
    )
    .bind(author_id)
    .fetch_one(pool)
    .await?;
    let mut tx = pool.begin().await?;
    replace_usages_tx(
        &mut tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::AlbumId,
            owner_id: album_id,
            body: None,
            cover_file_id: Some(file_a),
            attachment_file_id: None,
            album_photo_file_ids: vec![file_a, file_b, file_a],
            profile_file_ids: Vec::new(),
        },
    )
    .await?;
    tx.commit().await?;
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT file_id, kind FROM portal_media_usages WHERE album_id = $1 ORDER BY kind, file_id",
    )
    .bind(album_id)
    .fetch_all(pool)
    .await?;
    assert_eq!(rows.len(), 3);
    assert!(rows.contains(&(file_a, "COVER".to_owned())));
    assert!(rows.contains(&(file_a, "ALBUM_PHOTO".to_owned())));
    assert!(rows.contains(&(file_b, "ALBUM_PHOTO".to_owned())));
    Ok(())
}

#[test]
fn files_and_media_openapi_contains_expected_paths_and_schemas() -> TestResult {
    #[derive(OpenApi)]
    #[openapi(info(title = "Portal Test"))]
    struct RootApi;

    let mut doc = RootApi::openapi();
    portal_service::modules::merge_openapi(&mut doc);
    let json = serde_json::to_value(&doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    for expected in [
        "/files/upload",
        "/files",
        "/files/{id}",
        "/portal/media",
        "/portal/media/{fileId}/usage",
        "/portal/public/media/{fileId}",
    ] {
        assert!(
            paths.contains_key(expected),
            "missing OpenAPI path {expected}"
        );
    }
    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    for schema in [
        "PortalFileResponseDto",
        "UploadFileForm",
        "FileInUseConflictEnvelope",
        "MediaLibraryItemDto",
        "MediaUsageDto",
        "MediaUsageOwnerDto",
        "MediaUsageOwnerType",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    assert_eq!(
        schemas["UploadFileForm"]["properties"]["file"]["format"],
        "binary"
    );
    Ok(())
}

async fn send_json_body(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    payload: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), 256 * 1024).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, json))
}

async fn upload_tracked_image(
    app: &Router,
    label: &str,
) -> Result<(Uuid, String), Box<dyn std::error::Error>> {
    let (st, body) = send_upload(
        app,
        "/files/upload?appKey=PORTAL",
        Some("tok-files"),
        &format!("{label}.jpg"),
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let id = Uuid::parse_str(body["data"]["id"].as_str().ok_or("missing file id")?)?;
    let key = body["data"]["storageKey"]
        .as_str()
        .ok_or("missing storage key")?
        .to_owned();
    Ok((id, key))
}

async fn assert_file_race_invariant(
    pool: &PgPool,
    storage: &InMemoryStorage,
    file_id: Uuid,
    storage_key: &str,
    attach_ok: bool,
    delete_status: StatusCode,
) -> TestResult {
    let is_deleted: bool =
        sqlx::query_scalar("SELECT deleted_at IS NOT NULL FROM files WHERE id = $1")
            .bind(file_id)
            .fetch_one(pool)
            .await?;
    if attach_ok {
        assert_eq!(delete_status, StatusCode::CONFLICT);
        assert!(!is_deleted, "attached file must not be soft-deleted");
        assert!(storage.contains(storage_key));
        assert!(!storage.was_deleted(storage_key));
    } else {
        assert_eq!(delete_status, StatusCode::NO_CONTENT);
        assert!(is_deleted);
        assert!(storage.was_deleted(storage_key));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_file_vs_concurrent_attach_is_linearizable(pool: PgPool) -> TestResult {
    let storage = Arc::new(InMemoryStorage::default());
    let state = build_state(pool.clone(), Arc::clone(&storage), Uuid::new_v4())?;
    let app = build_router(state);

    let (st_al, al_body) = send_json_body(
        &app,
        Method::POST,
        "/portal/albums",
        "tok-files",
        json!({ "title": "Album Race", "eventDate": "2026-12-10" }),
    )
    .await?;
    assert_eq!(st_al, StatusCode::CREATED);
    let album_id = al_body["data"]["id"].as_str().ok_or("album id")?;

    for idx in 0..15_usize {
        let (file_id, key) = upload_tracked_image(&app, &format!("post-race-{idx}")).await?;
        let del_uri = format!("/files/{file_id}");
        let del_fut = send_req(&app, Method::DELETE, &del_uri, Some("tok-files"));
        let post_fut = send_json_body(
            &app,
            Method::POST,
            "/portal/posts",
            "tok-files",
            json!({
                "type": "BERITA",
                "title": format!("Race Post {idx}"),
                "summary": "Ringkasan",
                "body": "<p>Isi</p>",
                "coverFileId": file_id,
                "coverAltText": "Alt"
            }),
        );
        let (del_res, post_res) = tokio::join!(del_fut, post_fut);
        let (del_st, del_body) = del_res?;
        let (post_st, _) = post_res?;
        if post_st == StatusCode::CREATED {
            assert_eq!(del_body["code"], "FILE_IN_USE");
            let usages: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM portal_media_usages WHERE file_id = $1")
                    .bind(file_id)
                    .fetch_one(&pool)
                    .await?;
            assert_eq!(usages, 1);
            assert_file_race_invariant(&pool, &storage, file_id, &key, true, del_st).await?;
        } else {
            assert_eq!(post_st, StatusCode::BAD_REQUEST);
            let refs: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM portal_posts WHERE cover_file_id = $1")
                    .bind(file_id)
                    .fetch_one(&pool)
                    .await?;
            assert_eq!(refs, 0);
            assert_file_race_invariant(&pool, &storage, file_id, &key, false, del_st).await?;
        }
    }

    for idx in 0..15_usize {
        let (file_id, key) = upload_tracked_image(&app, &format!("photo-race-{idx}")).await?;
        let del_uri = format!("/files/{file_id}");
        let photo_uri = format!("/portal/albums/{album_id}/photos");
        let del_fut = send_req(&app, Method::DELETE, &del_uri, Some("tok-files"));
        let photo_fut = send_json_body(
            &app,
            Method::POST,
            &photo_uri,
            "tok-files",
            json!({ "fileId": file_id, "altText": "Foto" }),
        );
        let (del_res, photo_res) = tokio::join!(del_fut, photo_fut);
        let (del_st, del_body) = del_res?;
        let (photo_st, _) = photo_res?;
        if photo_st == StatusCode::CREATED {
            assert_eq!(del_body["code"], "FILE_IN_USE");
            assert_file_race_invariant(&pool, &storage, file_id, &key, true, del_st).await?;
        } else {
            assert_eq!(photo_st, StatusCode::BAD_REQUEST);
            assert_file_race_invariant(&pool, &storage, file_id, &key, false, del_st).await?;
        }
    }

    for idx in 0..15_usize {
        let (file_id, key) = upload_tracked_image(&app, &format!("draft-race-{idx}")).await?;
        let del_uri = format!("/files/{file_id}");
        let del_fut = send_req(&app, Method::DELETE, &del_uri, Some("tok-files"));
        let draft_fut = send_json_body(
            &app,
            Method::PUT,
            "/portal/school-profile/draft",
            "tok-files",
            json!({
                "hero": {
                    "headline": "Madrasah",
                    "description": "Deskripsi",
                    "primaryCtaLabel": "Daftar",
                    "primaryCtaUrl": "/daftar",
                    "slides": [{
                        "fileId": file_id,
                        "builtInSrc": "/hero/baiat.webp",
                        "title": "Slide",
                        "caption": "Cap",
                        "alt": "Alt"
                    }]
                },
                "about": {
                    "principalGreetingTitle": "Sambutan",
                    "principalGreetingBody": "Assalamu'alaikum",
                    "principalPhotoFileId": null,
                    "history": null,
                    "vision": "Visi",
                    "missions": ["Misi 1"],
                    "serviceHours": "07.00 - 15.00",
                    "accreditation": { "grade": "A", "certificateNumber": null, "year": 2025 }
                },
                "highlights": [{ "title": "H1", "description": "D1" }],
                "gravityPills": ["Tahfidz"]
            }),
        );
        let (del_res, draft_res) = tokio::join!(del_fut, draft_fut);
        let (del_st, del_body) = del_res?;
        let (draft_st, _) = draft_res?;
        if draft_st == StatusCode::OK {
            assert_eq!(del_body["code"], "FILE_IN_USE");
            assert_file_race_invariant(&pool, &storage, file_id, &key, true, del_st).await?;
            let (st_clr, _) = send_json_body(
                &app,
                Method::PUT,
                "/portal/school-profile/draft",
                "tok-files",
                json!({
                    "hero": {
                        "headline": "Madrasah",
                        "description": "Deskripsi",
                        "primaryCtaLabel": "Daftar",
                        "primaryCtaUrl": "/daftar",
                        "slides": []
                    },
                    "about": {
                        "principalGreetingTitle": "Sambutan",
                        "principalGreetingBody": "Assalamu'alaikum",
                        "principalPhotoFileId": null,
                        "history": null,
                        "vision": "Visi",
                        "missions": ["Misi 1"],
                        "serviceHours": "07.00 - 15.00",
                        "accreditation": { "grade": "A", "certificateNumber": null, "year": 2025 }
                    },
                    "highlights": [{ "title": "H1", "description": "D1" }],
                    "gravityPills": ["Tahfidz"]
                }),
            )
            .await?;
            assert_eq!(st_clr, StatusCode::OK);
        } else {
            assert_eq!(draft_st, StatusCode::BAD_REQUEST);
            assert_file_race_invariant(&pool, &storage, file_id, &key, false, del_st).await?;
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn save_draft_succeeds_under_single_connection_pool(pool: PgPool) -> TestResult {
    let single_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(2))
        .connect_with((*pool.connect_options()).clone())
        .await?;
    let storage = Arc::new(InMemoryStorage::default());
    let state = build_state(single_pool.clone(), storage, Uuid::new_v4())?;
    let app = build_router(state);
    let (file_id, _) = upload_tracked_image(&app, "single-pool").await?;

    let (st, body) = send_json_body(
        &app,
        Method::PUT,
        "/portal/school-profile/draft",
        "tok-files",
        json!({
            "hero": {
                "headline": "Madrasah",
                "description": "Deskripsi",
                "primaryCtaLabel": "Daftar",
                "primaryCtaUrl": "/daftar",
                "slides": [{
                    "fileId": file_id,
                    "builtInSrc": "/hero/baiat.webp",
                    "title": "Slide",
                    "caption": "Cap",
                    "alt": "Alt"
                }]
            },
            "about": {
                "principalGreetingTitle": "Sambutan",
                "principalGreetingBody": "Assalamu'alaikum",
                "principalPhotoFileId": null,
                "history": null,
                "vision": "Visi",
                "missions": ["Misi 1"],
                "serviceHours": "07.00 - 15.00",
                "accreditation": { "grade": "A", "certificateNumber": null, "year": 2025 }
            },
            "highlights": [{ "title": "H1", "description": "D1" }],
            "gravityPills": ["Tahfidz"]
        }),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["hasUnpublishedChanges"], true);
    Ok(())
}
