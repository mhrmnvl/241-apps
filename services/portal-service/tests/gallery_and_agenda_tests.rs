mod common;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, LOCATION};
use axum::http::{Method, Request, StatusCode};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use service_kit::audit_log::{AuditLogClient, AuditLogEntry};
use service_kit::error::AppError;
use service_kit::identity::{Identity, IdentityPort};
use service_kit::service_client::ServiceClient;
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;

use portal_service::app::build_router;
use portal_service::clients::school_snapshot::{HttpSchoolSnapshot, SchoolSnapshotPort};
use portal_service::config::PortalConfig;
use portal_service::modules::agenda::{
    AgendaMetaRecord, AgendaSummaryDto, find_public_meta as find_agenda_meta,
    find_upcoming as find_upcoming_agendas, find_visible_for_sitemap as find_agenda_sitemap,
    normalize_due_scheduled as normalize_due_agendas, search_public as search_public_agendas,
};
use portal_service::modules::gallery::{
    AlbumMetaRecord, AlbumSummaryDto, GalleryPhotoDto, find_latest_public_albums,
    find_public_meta as find_album_meta, find_visible_for_sitemap as find_album_sitemap,
    normalize_due_scheduled as normalize_due_albums, search_public_albums,
};
use portal_service::modules::merge_openapi;
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::{PortalState, S3PresignConfig};
use service_kit::profiles::{NameProfile, ProfileLookup};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct FakeIdentity {
    tokens: HashMap<String, Identity>,
}

impl FakeIdentity {
    fn new(user_id: Uuid) -> Self {
        let mut tokens = HashMap::new();
        tokens.insert(
            "tok-portal".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "editor-portal".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: vec![
                    "portal-albums.read".to_owned(),
                    "portal-albums.create".to_owned(),
                    "portal-albums.update".to_owned(),
                    "portal-albums.publish".to_owned(),
                    "portal-albums.delete".to_owned(),
                    "portal-agendas.read".to_owned(),
                    "portal-agendas.create".to_owned(),
                    "portal-agendas.update".to_owned(),
                    "portal-agendas.publish".to_owned(),
                    "portal-agendas.delete".to_owned(),
                ],
            },
        );
        tokens.insert(
            "tok-read-only".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "reader".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: vec![
                    "portal-albums.read".to_owned(),
                    "portal-agendas.read".to_owned(),
                ],
            },
        );
        tokens.insert(
            "tok-none".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "viewer".to_owned(),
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

#[derive(Default)]
struct NoopAudit;

#[async_trait]
impl AuditLogClient for NoopAudit {
    async fn create(&self, _entry: AuditLogEntry) -> Result<(), AppError> {
        Ok(())
    }
}

#[derive(Default)]
struct NoopStorage;

#[async_trait]
impl ObjectStoragePort for NoopStorage {
    async fn put(&self, _key: &str, _bytes: Vec<u8>, _content_type: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _key: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

struct FakeProfileLookup {
    fail_outage: AtomicBool,
}

#[async_trait]
impl ProfileLookup<NameProfile> for FakeProfileLookup {
    async fn find_by_user_ids(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, NameProfile>, AppError> {
        if self.fail_outage.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(HashMap::new())
    }
}

fn test_portal_config() -> Result<PortalConfig, Box<dyn std::error::Error>> {
    let env = HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://u:p@localhost:5432/portal".to_owned(),
        ),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:4100".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN", "prov-tok".repeat(4)),
        ("S3_ENDPOINT", "http://127.0.0.1:9000".to_owned()),
        ("S3_BUCKET", "portal-bucket".to_owned()),
        ("S3_ACCESS_KEY_ID", "ak-test".to_owned()),
        ("S3_SECRET_ACCESS_KEY", "sk-test".to_owned()),
    ]);
    Ok(PortalConfig::from_env_with(|k| env.get(k).cloned())?)
}

fn build_harness(pool: PgPool) -> Result<Router, Box<dyn std::error::Error>> {
    let author_id = Uuid::new_v4();
    let cfg = test_portal_config()?;
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        "prov-tok".repeat(4),
        Duration::from_secs(3),
    );
    let profile_lookup: Arc<dyn ProfileLookup<NameProfile>> = Arc::new(FakeProfileLookup {
        fail_outage: AtomicBool::new(false),
    });
    let school_snapshot: Arc<dyn SchoolSnapshotPort> = Arc::new(HttpSchoolSnapshot::new(
        client,
        cfg.platform.identity_service_url.clone(),
        None,
        None,
        None,
        Arc::clone(&profile_lookup),
        cfg.school_snapshot_cache_ttl,
    ));
    let state = PortalState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(FakeIdentity::new(author_id)),
        audit_log: Arc::new(NoopAudit),
        storage: Arc::new(NoopStorage),
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup,
        employee_directory: common::no_employees(),
        admission_info: common::no_admission(),
        library_shelf: common::no_library(),
        school_snapshot,
        public_cache: PublicCache::new(cfg.portal_public_cache_ttl, 512),
        portal_base_url: cfg.portal_base_url,
    };
    Ok(build_router(state))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Option<String>, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req_body = match body {
        Some(val) => {
            builder = builder.header(CONTENT_TYPE, "application/json");
            Body::from(serde_json::to_vec(&val)?)
        }
        None => Body::empty(),
    };
    let resp = app.clone().oneshot(builder.body(req_body)?).await?;
    let status = resp.status();
    let location = resp
        .headers()
        .get(LOCATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let raw = to_bytes(resp.into_body(), 512 * 1024).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, location, json))
}

async fn insert_test_file(pool: &PgPool, key_suffix: &str) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $2, 'photo.jpg', 'image/jpeg', 1234, $3)",
    )
    .bind(id)
    .bind(format!("{id}.jpg"))
    .bind(format!("portal/files/Umum/{id}-{key_suffix}.jpg"))
    .execute(pool)
    .await?;
    Ok(id)
}

async fn assert_media_reachable(app: &Router, file_id: Uuid, expected: bool) -> TestResult {
    let (status, location, _) = send_json(
        app,
        Method::GET,
        &format!("/portal/public/media/{file_id}"),
        None,
        None,
    )
    .await?;
    if expected {
        assert_eq!(status, StatusCode::FOUND);
        assert!(location.is_some());
    } else {
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    Ok(())
}

struct GalleryFixtures {
    cover_id: Uuid,
    f1: Uuid,
    f2: Uuid,
    f3: Uuid,
    deleted_file_id: Uuid,
    id1: String,
    id2: String,
    slug2: String,
    pid1: String,
    pid2: String,
    pid3: String,
}

async fn assert_gallery_auth_and_validation(app: &Router, deleted_file_id: Uuid) -> TestResult {
    let (st401, _, _) = send_json(app, Method::GET, "/portal/albums", None, None).await?;
    assert_eq!(st401, StatusCode::UNAUTHORIZED);
    let (st403, _, _) =
        send_json(app, Method::GET, "/portal/albums", Some("tok-none"), None).await?;
    assert_eq!(st403, StatusCode::FORBIDDEN);
    let (st_ro, _, _) = send_json(
        app,
        Method::POST,
        "/portal/albums",
        Some("tok-read-only"),
        Some(json!({ "title": "A", "eventDate": "2026-12-10" })),
    )
    .await?;
    assert_eq!(st_ro, StatusCode::FORBIDDEN);

    let (st_bad_date, _, _) = send_json(
        app,
        Method::POST,
        "/portal/albums",
        Some("tok-portal"),
        Some(json!({ "title": "Bad", "eventDate": "not-a-date" })),
    )
    .await?;
    assert_eq!(st_bad_date, StatusCode::BAD_REQUEST);

    let (st_del_cov, _, _) = send_json(
        app,
        Method::POST,
        "/portal/albums",
        Some("tok-portal"),
        Some(json!({
            "title": "Bad Cover",
            "eventDate": "2026-12-10",
            "coverFileId": deleted_file_id
        })),
    )
    .await?;
    assert_eq!(st_del_cov, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn create_gallery_pair(
    app: &Router,
    cover_id: Uuid,
) -> Result<(String, String, String), Box<dyn std::error::Error>> {
    let (st_c1, _, c1) = send_json(
        app,
        Method::POST,
        "/portal/albums",
        Some("tok-portal"),
        Some(json!({
            "title": "Wisuda Siswa",
            "description": "  Dokumentasi wisuda  ",
            "eventDate": "2026-12-10T20:00:00-05:00",
            "coverFileId": cover_id
        })),
    )
    .await?;
    assert_eq!(st_c1, StatusCode::CREATED);
    assert_eq!(c1["data"]["eventDate"], "2026-12-11");
    assert_eq!(c1["data"]["slug"], "wisuda-siswa");
    assert_eq!(c1["data"]["status"], "DRAFT");

    let (st_c2, _, c2) = send_json(
        app,
        Method::POST,
        "/portal/albums",
        Some("tok-portal"),
        Some(json!({
            "title": "Wisuda Siswa",
            "eventDate": "2026-12-15"
        })),
    )
    .await?;
    assert_eq!(st_c2, StatusCode::CREATED);
    assert_eq!(c2["data"]["eventDate"], "2026-12-15");
    assert_eq!(c2["data"]["slug"], "wisuda-siswa-2");
    assert!(c2["data"]["coverImageUrl"].is_null());

    Ok((
        c1["data"]["id"].as_str().ok_or("id1")?.to_owned(),
        c2["data"]["id"].as_str().ok_or("id2")?.to_owned(),
        c2["data"]["slug"].as_str().ok_or("slug2")?.to_owned(),
    ))
}

async fn add_photo(
    app: &Router,
    album_id: &str,
    file_id: Uuid,
    alt_text: &str,
    caption: Option<&str>,
    expected_order: i64,
) -> Result<String, Box<dyn std::error::Error>> {
    let (st, _, body) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{album_id}/photos"),
        Some("tok-portal"),
        Some(json!({ "fileId": file_id, "altText": alt_text, "caption": caption })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(body["data"]["displayOrder"], expected_order);
    if caption.is_some_and(|c| c.trim().is_empty()) {
        assert!(body["data"]["caption"].is_null());
    }
    Ok(body["data"]["id"].as_str().ok_or("photo id")?.to_owned())
}

async fn assert_gallery_publish_422_and_photo_add(
    app: &Router,
    fx: &mut GalleryFixtures,
) -> TestResult {
    let (st_422, _, body_422) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/publish", fx.id1),
        Some("tok-portal"),
        Some(json!({ "version": 0 })),
    )
    .await?;
    assert_eq!(st_422, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_422["code"], "INCOMPLETE_CONTENT");
    assert_eq!(body_422["data"]["missingFields"], json!(["photos"]));

    let (st_blank_alt, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/photos", fx.id1),
        Some("tok-portal"),
        Some(json!({ "fileId": fx.f1, "altText": "   " })),
    )
    .await?;
    assert_eq!(st_blank_alt, StatusCode::BAD_REQUEST);

    let (st_del_file, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/photos", fx.id1),
        Some("tok-portal"),
        Some(json!({ "fileId": fx.deleted_file_id, "altText": "Alt" })),
    )
    .await?;
    assert_eq!(st_del_file, StatusCode::BAD_REQUEST);

    fx.pid1 = add_photo(app, &fx.id1, fx.f1, "Foto satu", Some("Cap 1"), 0).await?;
    fx.pid2 = add_photo(app, &fx.id1, fx.f2, "Foto dua", None, 1).await?;
    fx.pid3 = add_photo(app, &fx.id1, fx.f3, "Foto tiga", Some("   "), 2).await?;
    Ok(())
}

async fn assert_gallery_reorder_and_photo_patch(app: &Router, fx: &GalleryFixtures) -> TestResult {
    let (st_unk, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}/photos/order", fx.id1),
        Some("tok-portal"),
        Some(json!({ "photoIds": [Uuid::new_v4()] })),
    )
    .await?;
    assert_eq!(st_unk, StatusCode::BAD_REQUEST);

    let (st_dup, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}/photos/order", fx.id1),
        Some("tok-portal"),
        Some(json!({ "photoIds": [fx.pid1, fx.pid1] })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::BAD_REQUEST);

    let (st_ord, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}/photos/order", fx.id1),
        Some("tok-portal"),
        Some(json!({ "photoIds": [fx.pid3, fx.pid1, fx.pid2] })),
    )
    .await?;
    assert_eq!(st_ord, StatusCode::NO_CONTENT);

    let (st_patch_p, _, patched_p) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}/photos/{}", fx.id1, fx.pid1),
        Some("tok-portal"),
        Some(json!({ "caption": "", "altText": "Foto satu baru" })),
    )
    .await?;
    assert_eq!(st_patch_p, StatusCode::OK);
    assert!(patched_p["data"]["caption"].is_null());
    assert_eq!(patched_p["data"]["altText"], "Foto satu baru");
    Ok(())
}

async fn assert_gallery_patch_errors_and_clear(app: &Router, fx: &GalleryFixtures) -> TestResult {
    let (st_v409, _, v409) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}", fx.id1),
        Some("tok-portal"),
        Some(json!({ "version": 99, "title": "Stale" })),
    )
    .await?;
    assert_eq!(st_v409, StatusCode::CONFLICT);
    assert_eq!(v409["code"], "CONCURRENT_MODIFICATION");

    let (st_slug409, _, s409) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}", fx.id1),
        Some("tok-portal"),
        Some(json!({ "version": 0, "slug": fx.slug2 })),
    )
    .await?;
    assert_eq!(st_slug409, StatusCode::CONFLICT);
    assert_eq!(s409["code"], "DUPLICATE_SLUG");

    let (st_clr, _, cleared) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}", fx.id1),
        Some("tok-portal"),
        Some(json!({ "version": 0, "description": null, "coverFileId": null })),
    )
    .await?;
    assert_eq!(st_clr, StatusCode::OK);
    assert!(cleared["data"]["description"].is_null());
    assert!(cleared["data"]["coverFileId"].is_null());
    assert!(cleared["data"]["coverImageUrl"].is_null());
    Ok(())
}

async fn assert_gallery_publish_and_media(app: &Router, fx: &GalleryFixtures) -> TestResult {
    let (st_past_sched, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/publish", fx.id1),
        Some("tok-portal"),
        Some(json!({
            "version": 1,
            "scheduledAt": (Timestamp::now() - SignedDuration::from_mins(5)).to_string()
        })),
    )
    .await?;
    assert_eq!(st_past_sched, StatusCode::BAD_REQUEST);

    let (st_pub1, _, pub1) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/publish", fx.id1),
        Some("tok-portal"),
        Some(json!({ "version": 1 })),
    )
    .await?;
    assert_eq!(st_pub1, StatusCode::OK);
    assert_eq!(pub1["data"]["status"], "PUBLISHED");

    assert_media_reachable(app, fx.cover_id, false).await?;
    assert_media_reachable(app, fx.f1, true).await?;
    assert_media_reachable(app, fx.f2, true).await?;
    assert_media_reachable(app, fx.f3, true).await?;
    Ok(())
}

async fn assert_gallery_cover_and_second_publish(app: &Router, fx: &GalleryFixtures) -> TestResult {
    let (st_set_cov, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{}", fx.id1),
        Some("tok-portal"),
        Some(json!({ "version": 2, "coverFileId": fx.cover_id })),
    )
    .await?;
    assert_eq!(st_set_cov, StatusCode::OK);
    assert_media_reachable(app, fx.cover_id, true).await?;

    add_photo(app, &fx.id2, fx.f2, "Album 2 foto", None, 0).await?;
    let (st_pub2, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/publish", fx.id2),
        Some("tok-portal"),
        Some(json!({ "version": 0 })),
    )
    .await?;
    assert_eq!(st_pub2, StatusCode::OK);
    Ok(())
}

async fn assert_gallery_public_list(app: &Router, fx: &GalleryFixtures) -> TestResult {
    let (st_list, _, pub_list) =
        send_json(app, Method::GET, "/portal/public/albums", None, None).await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(
        pub_list["meta"],
        json!({ "total": 2, "page": 1, "limit": 24 })
    );
    assert!(pub_list["meta"].get("totalPages").is_none());
    assert_eq!(pub_list["data"][0]["id"], fx.id2);
    assert!(pub_list["data"][0]["coverImageUrl"].is_null());
    assert_eq!(pub_list["data"][1]["id"], fx.id1);
    assert_eq!(
        pub_list["data"][1]["coverImageUrl"],
        format!("/portal/public/media/{}", fx.cover_id)
    );
    Ok(())
}

async fn assert_gallery_public_detail(app: &Router, fx: &GalleryFixtures) -> TestResult {
    let (st_det, _, pub_det) = send_json(
        app,
        Method::GET,
        "/portal/public/albums/wisuda-siswa?page=1&limit=2",
        None,
        None,
    )
    .await?;
    assert_eq!(st_det, StatusCode::OK);
    assert_eq!(pub_det["data"]["photoCount"], 3);
    assert_eq!(
        pub_det["data"]["photos"]["meta"],
        json!({ "total": 3, "page": 1, "limit": 2 })
    );
    let first_photo: GalleryPhotoDto =
        serde_json::from_value(pub_det["data"]["photos"]["data"][0].clone())?;
    assert_eq!(
        first_photo.image_url,
        format!("/portal/public/media/{}", fx.f3)
    );
    assert_eq!(
        pub_det["data"]["photos"]["data"][1]["imageUrl"],
        format!("/portal/public/media/{}", fx.f1)
    );

    let (st_det2, _, pub_det2) = send_json(
        app,
        Method::GET,
        &format!("/portal/public/albums/{}", fx.slug2),
        None,
        None,
    )
    .await?;
    assert_eq!(st_det2, StatusCode::OK);
    assert!(pub_det2["data"]["coverImageUrl"].is_null());
    Ok(())
}

async fn assert_gallery_photo_delete_and_unpublish(
    app: &Router,
    fx: &GalleryFixtures,
) -> TestResult {
    let (st_del_p, _, _) = send_json(
        app,
        Method::DELETE,
        &format!("/portal/albums/{}/photos/{}", fx.id1, fx.pid2),
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_del_p, StatusCode::NO_CONTENT);
    assert_media_reachable(app, fx.f2, true).await?;

    let (st_unpub2, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/unpublish", fx.id2),
        Some("tok-portal"),
        Some(json!({ "version": 1 })),
    )
    .await?;
    assert_eq!(st_unpub2, StatusCode::OK);
    assert_media_reachable(app, fx.f2, false).await?;

    let (st_unpub1, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{}/unpublish", fx.id1),
        Some("tok-portal"),
        Some(json!({ "version": 3 })),
    )
    .await?;
    assert_eq!(st_unpub1, StatusCode::OK);
    assert_media_reachable(app, fx.cover_id, false).await?;
    assert_media_reachable(app, fx.f1, false).await?;
    Ok(())
}

async fn assert_gallery_soft_delete(app: &Router, fx: &GalleryFixtures) -> TestResult {
    let (st_del_al, _, _) = send_json(
        app,
        Method::DELETE,
        &format!("/portal/albums/{}", fx.id1),
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_del_al, StatusCode::NO_CONTENT);

    let (st_get_del, _, _) = send_json(
        app,
        Method::GET,
        &format!("/portal/albums/{}", fx.id1),
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_get_del, StatusCode::NOT_FOUND);

    let (st_adm_incl, _, adm_incl) = send_json(
        app,
        Method::GET,
        "/portal/albums?includeDeleted=true",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_adm_incl, StatusCode::OK);
    assert_eq!(adm_incl["meta"]["total"], 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn gallery_album_photo_crud_reorder_publish_422_and_media_auth(pool: PgPool) -> TestResult {
    let app = build_harness(pool.clone())?;
    let cover_id = insert_test_file(&pool, "cov").await?;
    let f1 = insert_test_file(&pool, "f1").await?;
    let f2 = insert_test_file(&pool, "f2").await?;
    let f3 = insert_test_file(&pool, "f3").await?;
    let deleted_file_id = insert_test_file(&pool, "del").await?;
    sqlx::query("UPDATE files SET deleted_at = now() WHERE id = $1")
        .bind(deleted_file_id)
        .execute(&pool)
        .await?;

    assert_gallery_auth_and_validation(&app, deleted_file_id).await?;
    let (id1, id2, slug2) = create_gallery_pair(&app, cover_id).await?;
    let mut fx = GalleryFixtures {
        cover_id,
        f1,
        f2,
        f3,
        deleted_file_id,
        id1,
        id2,
        slug2,
        pid1: String::new(),
        pid2: String::new(),
        pid3: String::new(),
    };
    assert_gallery_publish_422_and_photo_add(&app, &mut fx).await?;
    assert_gallery_reorder_and_photo_patch(&app, &fx).await?;
    assert_gallery_patch_errors_and_clear(&app, &fx).await?;
    assert_gallery_publish_and_media(&app, &fx).await?;
    assert_gallery_cover_and_second_publish(&app, &fx).await?;
    assert_gallery_public_list(&app, &fx).await?;
    assert_gallery_public_detail(&app, &fx).await?;
    assert_gallery_photo_delete_and_unpublish(&app, &fx).await?;
    assert_gallery_soft_delete(&app, &fx).await?;
    Ok(())
}

async fn create_agenda_item(
    app: &Router,
    title: &str,
    description: &str,
    start_offset_hours: i64,
    end_offset_hours: i64,
    cover_file_id: Option<Uuid>,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let now = Timestamp::now();
    let (st, _, body) = send_json(
        app,
        Method::POST,
        "/portal/agenda",
        Some("tok-portal"),
        Some(json!({
            "title": title,
            "description": description,
            "startTime": (now + SignedDuration::from_hours(start_offset_hours)).to_string(),
            "endTime": (now + SignedDuration::from_hours(end_offset_hours)).to_string(),
            "location": "Aula Madrasah",
            "coverFileId": cover_file_id,
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let id = body["data"]["id"].as_str().ok_or("agenda id")?.to_owned();
    let slug = body["data"]["slug"]
        .as_str()
        .ok_or("agenda slug")?
        .to_owned();
    Ok((id, slug))
}

async fn assert_agenda_auth_and_bad_times(app: &Router) -> TestResult {
    let (st401, _, _) = send_json(app, Method::GET, "/portal/agenda", None, None).await?;
    assert_eq!(st401, StatusCode::UNAUTHORIZED);
    let (st403, _, _) =
        send_json(app, Method::GET, "/portal/agenda", Some("tok-none"), None).await?;
    assert_eq!(st403, StatusCode::FORBIDDEN);
    let (st_ro, _, _) = send_json(
        app,
        Method::POST,
        "/portal/agenda",
        Some("tok-read-only"),
        Some(json!({
            "title": "X",
            "description": "<p>Y</p>",
            "startTime": Timestamp::now().to_string(),
            "endTime": (Timestamp::now() + SignedDuration::from_hours(1)).to_string(),
            "location": "Aula"
        })),
    )
    .await?;
    assert_eq!(st_ro, StatusCode::FORBIDDEN);

    let now = Timestamp::now();
    let (st_bad_time, _, _) = send_json(
        app,
        Method::POST,
        "/portal/agenda",
        Some("tok-portal"),
        Some(json!({
            "title": "Bad Time",
            "description": "<p>Desc</p>",
            "startTime": (now + SignedDuration::from_hours(3)).to_string(),
            "endTime": (now + SignedDuration::from_hours(2)).to_string(),
            "location": "Aula"
        })),
    )
    .await?;
    assert_eq!(st_bad_time, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn assert_agenda_create_and_patch(
    app: &Router,
    cover_id: Uuid,
    body_id: Uuid,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let html = format!(
        "<p>Agenda resmi</p><script>alert(1)</script><img src=\"/portal/public/media/{body_id}\" alt=\"b\">"
    );
    let (id1, slug1) = create_agenda_item(app, "Rapat Guru", &html, 5, 7, Some(cover_id)).await?;

    let (st_get, _, got) = send_json(
        app,
        Method::GET,
        &format!("/portal/agenda/{id1}"),
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    let desc = got["data"]["description"].as_str().ok_or("desc")?;
    assert!(!desc.contains("<script"));
    assert!(desc.contains(&format!("/portal/public/media/{body_id}")));

    let (st_patch_bad_end, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/agenda/{id1}"),
        Some("tok-portal"),
        Some(json!({
            "version": 0,
            "endTime": (Timestamp::now() + SignedDuration::from_hours(4)).to_string()
        })),
    )
    .await?;
    assert_eq!(st_patch_bad_end, StatusCode::BAD_REQUEST);

    let (st_v409, _, v409) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/agenda/{id1}"),
        Some("tok-portal"),
        Some(json!({ "version": 8, "title": "Stale" })),
    )
    .await?;
    assert_eq!(st_v409, StatusCode::CONFLICT);
    assert_eq!(v409["code"], "CONCURRENT_MODIFICATION");
    Ok((id1, slug1))
}

async fn assert_agenda_publish_archive(
    app: &Router,
    id1: &str,
    cover_id: Uuid,
    body_id: Uuid,
) -> TestResult {
    let (st_past_sched, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id1}/publish"),
        Some("tok-portal"),
        Some(json!({
            "version": 0,
            "scheduledAt": (Timestamp::now() - SignedDuration::from_mins(1)).to_string()
        })),
    )
    .await?;
    assert_eq!(st_past_sched, StatusCode::BAD_REQUEST);

    let (st_pub, _, pub_res) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id1}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 0 })),
    )
    .await?;
    assert_eq!(st_pub, StatusCode::OK);
    assert_eq!(pub_res["data"]["status"], "PUBLISHED");
    assert_media_reachable(app, cover_id, true).await?;
    assert_media_reachable(app, body_id, true).await?;

    let (st_arch, _, arch_res) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id1}/archive"),
        Some("tok-portal"),
        Some(json!({ "version": 1 })),
    )
    .await?;
    assert_eq!(st_arch, StatusCode::OK);
    assert_eq!(arch_res["data"]["status"], "ARCHIVED");
    assert!(arch_res["data"]["publishedAt"].is_string());
    assert_media_reachable(app, cover_id, false).await?;

    let (st_pub_again, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id1}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 2 })),
    )
    .await?;
    assert_eq!(st_pub_again, StatusCode::OK);
    Ok(())
}

async fn as_editor(
    app: &Router,
    method: Method,
    path: &str,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (status, _, body) = send_json(app, method, path, Some("tok-portal"), None).await?;
    Ok((status, body))
}

async fn assert_listed_as_deleted(app: &Router, id: &str) -> TestResult {
    let (_, trash) = as_editor(app, Method::GET, "/portal/agenda?includeDeleted=true").await?;
    let rows = trash["data"].as_array().ok_or("agenda rows")?;
    let removed = rows.iter().find(|row| row["id"] == id);
    assert!(removed.ok_or("removed agenda")?["deletedAt"].is_string());
    Ok(())
}

async fn assert_agenda_delete_and_restore(
    app: &Router,
    pool: &PgPool,
    id1: &str,
    slug1: &str,
    cover_id: Uuid,
) -> TestResult {
    let one = format!("/portal/agenda/{id1}");
    let restore = format!("{one}/restore");
    let (st_rest_active, _) = as_editor(app, Method::POST, &restore).await?;
    assert_eq!(st_rest_active, StatusCode::BAD_REQUEST);

    let (st_rm, _) = as_editor(app, Method::DELETE, &one).await?;
    assert_eq!(st_rm, StatusCode::NO_CONTENT);
    assert_media_reachable(app, cover_id, false).await?;

    assert_listed_as_deleted(app, id1).await?;

    let uuid1 = Uuid::parse_str(id1)?;
    sqlx::query(
        "UPDATE portal_agenda_entries SET deleted_at = now() - INTERVAL '45 days' WHERE id = $1",
    )
    .bind(uuid1)
    .execute(pool)
    .await?;

    let (st_rest, restored) = as_editor(app, Method::POST, &restore).await?;
    assert_eq!(st_rest, StatusCode::OK);
    assert_eq!(restored["data"]["status"], "PUBLISHED");
    assert_eq!(restored["data"]["deletedAt"], Value::Null);

    let (st_view, _, viewed) = send_json(
        app,
        Method::GET,
        &format!("/portal/public/agenda/{slug1}"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_view, StatusCode::OK);
    assert_eq!(viewed["data"]["id"], id1);
    Ok(())
}

async fn assert_agenda_unpublish_republish(app: &Router, id1: &str) -> TestResult {
    let (st_unpub, _, unpub) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id1}/unpublish"),
        Some("tok-portal"),
        Some(json!({ "version": 4 })),
    )
    .await?;
    assert_eq!(st_unpub, StatusCode::OK);
    assert_eq!(unpub["data"]["status"], "DRAFT");

    let (st_pub_re, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id1}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 5 })),
    )
    .await?;
    assert_eq!(st_pub_re, StatusCode::OK);
    Ok(())
}

async fn seed_agenda_scope_items(
    app: &Router,
) -> Result<(String, String, String, String, String), Box<dyn std::error::Error>> {
    let (id_soon, _) = create_agenda_item(app, "Upacara", "<p>Lapangan</p>", 1, 2, None).await?;
    let (id_past_old, slug_past_old) =
        create_agenda_item(app, "Rapat Lama", "<p>Lama</p>", -10, -8, None).await?;
    let (id_past_new, slug_past_new) =
        create_agenda_item(app, "Rapat Baru", "<p>Baru</p>", -3, -1, None).await?;
    let (id_future_sched, _) =
        create_agenda_item(app, "Terjadwal", "<p>Nanti</p>", 3, 4, None).await?;

    for id in [&id_soon, &id_past_old, &id_past_new] {
        let (st, _, _) = send_json(
            app,
            Method::POST,
            &format!("/portal/agenda/{id}/publish"),
            Some("tok-portal"),
            Some(json!({ "version": 0 })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
    }
    let (st_fs, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id_future_sched}/publish"),
        Some("tok-portal"),
        Some(json!({
            "version": 0,
            "scheduledAt": (Timestamp::now() + SignedDuration::from_hours(2)).to_string()
        })),
    )
    .await?;
    assert_eq!(st_fs, StatusCode::OK);
    Ok((
        id_soon,
        id_past_old,
        slug_past_old,
        id_past_new,
        slug_past_new,
    ))
}

async fn assert_agenda_past_and_detail(
    app: &Router,
    id_past_new: &str,
    id_past_old: &str,
    slug_past_new: &str,
    slug_past_old: &str,
) -> TestResult {
    let (st_past, _, past) = send_json(
        app,
        Method::GET,
        "/portal/public/agenda?scope=past&limit=10",
        None,
        None,
    )
    .await?;
    assert_eq!(st_past, StatusCode::OK);
    assert_eq!(past["meta"]["total"], 2);
    assert_eq!(past["data"][0]["id"], id_past_new);
    assert_eq!(past["data"][1]["id"], id_past_old);

    for slug in [slug_past_new, slug_past_old] {
        let (st_det, _, _) = send_json(
            app,
            Method::GET,
            &format!("/portal/public/agenda/{slug}"),
            None,
            None,
        )
        .await?;
        assert_eq!(st_det, StatusCode::OK);
    }
    Ok(())
}

async fn assert_agenda_public_scopes(app: &Router, id1: &str) -> TestResult {
    let (id_soon, id_past_old, slug_past_old, id_past_new, slug_past_new) =
        seed_agenda_scope_items(app).await?;

    let (st_up, _, up) = send_json(
        app,
        Method::GET,
        "/portal/public/agenda?scope=upcoming&limit=3",
        None,
        None,
    )
    .await?;
    assert_eq!(st_up, StatusCode::OK);
    assert_eq!(up["meta"], json!({ "total": 2, "page": 1, "limit": 3 }));
    assert_eq!(up["data"][0]["id"], id_soon);
    assert_eq!(up["data"][0]["title"], "Upacara");
    assert!(up["data"][0]["startTime"].is_string());
    assert!(up["data"][0]["endTime"].is_string());
    assert_eq!(up["data"][0]["location"], "Aula Madrasah");
    assert_eq!(up["data"][1]["id"], id1);

    assert_agenda_past_and_detail(
        app,
        &id_past_new,
        &id_past_old,
        &slug_past_new,
        &slug_past_old,
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn agenda_crud_lifecycle_restore_and_account_web_upcoming_contract(
    pool: PgPool,
) -> TestResult {
    let app = build_harness(pool.clone())?;
    let cover_id = insert_test_file(&pool, "ag-cov").await?;
    let body_id = insert_test_file(&pool, "ag-body").await?;
    assert_agenda_auth_and_bad_times(&app).await?;
    let (id1, slug1) = assert_agenda_create_and_patch(&app, cover_id, body_id).await?;
    assert_agenda_publish_archive(&app, &id1, cover_id, body_id).await?;
    assert_agenda_delete_and_restore(&app, &pool, &id1, &slug1, cover_id).await?;
    assert_agenda_unpublish_republish(&app, &id1).await?;
    assert_agenda_public_scopes(&app, &id1).await?;
    Ok(())
}

async fn assert_concurrent_album_slugs(app: &Router) -> Result<String, Box<dyn std::error::Error>> {
    let payload = json!({ "title": "Album Serentak", "eventDate": "2026-12-20" });
    let (r1, r2) = tokio::join!(
        send_json(
            app,
            Method::POST,
            "/portal/albums",
            Some("tok-portal"),
            Some(payload.clone())
        ),
        send_json(
            app,
            Method::POST,
            "/portal/albums",
            Some("tok-portal"),
            Some(payload)
        ),
    );
    let (st1, _, b1) = r1?;
    let (st2, _, b2) = r2?;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(st2, StatusCode::CREATED);
    let mut slugs = vec![
        b1["data"]["slug"].as_str().ok_or("s1")?.to_owned(),
        b2["data"]["slug"].as_str().ok_or("s2")?.to_owned(),
    ];
    slugs.sort();
    assert_eq!(
        slugs,
        vec!["album-serentak".to_owned(), "album-serentak-2".to_owned()]
    );
    Ok(b1["data"]["id"].as_str().ok_or("album_id")?.to_owned())
}

async fn assert_partial_reorder_and_admin_detail(
    app: &Router,
    album_id: &str,
    f1: Uuid,
    f2: Uuid,
    f3: Uuid,
) -> TestResult {
    let p1 = add_photo(app, album_id, f1, "Alt 1", None, 0).await?;
    let p2 = add_photo(app, album_id, f2, "Alt 2", None, 1).await?;
    let p3 = add_photo(app, album_id, f3, "Alt 3", None, 2).await?;
    let (st_part, _, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{album_id}/photos/order"),
        Some("tok-portal"),
        Some(json!({ "photoIds": [p2, p1] })),
    )
    .await?;
    assert_eq!(st_part, StatusCode::NO_CONTENT);

    let (st_det, _, det) = send_json(
        app,
        Method::GET,
        &format!("/portal/albums/{album_id}"),
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_det, StatusCode::OK);
    assert_eq!(det["data"]["photos"][0]["id"], p2);
    assert_eq!(det["data"]["photos"][1]["id"], p1);
    assert_eq!(det["data"]["photos"][2]["id"], p3);
    Ok(())
}

async fn assert_agenda_cover_clear(
    app: &Router,
    cover_id: Uuid,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let (id1, slug1) =
        create_agenda_item(app, "Agenda Satu", "<p>Isi</p>", 2, 4, Some(cover_id)).await?;
    let (st_pub, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id1}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 0 })),
    )
    .await?;
    assert_eq!(st_pub, StatusCode::OK);
    assert_media_reachable(app, cover_id, true).await?;

    let (st_clr, _, cleared) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/agenda/{id1}"),
        Some("tok-portal"),
        Some(json!({ "version": 1, "coverFileId": null })),
    )
    .await?;
    assert_eq!(st_clr, StatusCode::OK);
    assert!(cleared["data"]["coverFileId"].is_null());
    assert_media_reachable(app, cover_id, false).await?;
    Ok((id1, slug1))
}

async fn assert_agenda_slug_dup_and_admin_filters(app: &Router, slug1: &str) -> TestResult {
    let (id2, _) = create_agenda_item(app, "Agenda Dua", "<p>Isi</p>", 5, 6, None).await?;
    let (st_dup, _, dup) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/agenda/{id2}"),
        Some("tok-portal"),
        Some(json!({ "version": 0, "slug": slug1 })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    assert_eq!(dup["code"], "DUPLICATE_SLUG");

    let (st_flt, _, flt) = send_json(
        app,
        Method::GET,
        "/portal/agenda?status=PUBLISHED&search=Agenda+Satu",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_flt, StatusCode::OK);
    assert_eq!(flt["meta"]["total"], 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn gallery_and_agenda_concurrent_slugs_admin_detail_and_patch_clear(
    pool: PgPool,
) -> TestResult {
    let app = build_harness(pool.clone())?;
    let f1 = insert_test_file(&pool, "c1").await?;
    let f2 = insert_test_file(&pool, "c2").await?;
    let f3 = insert_test_file(&pool, "c3").await?;
    let cov = insert_test_file(&pool, "cov-ag").await?;
    let album_id = assert_concurrent_album_slugs(&app).await?;
    assert_partial_reorder_and_admin_detail(&app, &album_id, f1, f2, f3).await?;
    let (_id1, slug1) = assert_agenda_cover_clear(&app, cov).await?;
    assert_agenda_slug_dup_and_admin_filters(&app, &slug1).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn gallery_and_agenda_discovery_scheduler_and_exports(pool: PgPool) -> TestResult {
    let author_id = Uuid::new_v4();
    let now = Timestamp::now();
    let long_album_desc = "Dokumentasi kegiatan siswa madrasah ".repeat(8);
    let long_agenda_desc = format!("<p>{}</p>", "Agenda kajian bulanan siswa ".repeat(8));
    sqlx::query(
        "INSERT INTO portal_gallery_albums (title, slug, description, event_date, status, published_at, scheduled_at, author_id)
         VALUES
           ('Album Terbit', 'album-terbit', $4, '2026-12-01', 'PUBLISHED', $1, NULL, $3),
           ('Album Jadwal', 'album-jadwal', NULL, '2026-12-02', 'SCHEDULED', $2, $2, $3)",
    )
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(5)))
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(1)))
    .bind(author_id)
    .bind(&long_album_desc)
    .execute(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO portal_agenda_entries (title, slug, description, start_time, end_time, location, status, published_at, scheduled_at, author_id)
         VALUES
           ('Agenda Terbit', 'agenda-terbit', $6, $4, $5, 'Masjid', 'PUBLISHED', $1, NULL, $3),
           ('Agenda Jadwal', 'agenda-jadwal', '<p>Jadwal due</p>', $4, $5, 'Aula', 'SCHEDULED', $2, $2, $3)",
    )
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(5)))
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(1)))
    .bind(author_id)
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(2)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(3)))
    .bind(&long_agenda_desc)
    .execute(&pool)
    .await?;

    assert_eq!(normalize_due_albums(&pool, now).await?, 1);
    assert_eq!(normalize_due_agendas(&pool, now).await?, 1);

    let albums: Vec<AlbumSummaryDto> = find_latest_public_albums(&pool, 6, now).await?;
    assert_eq!(albums.len(), 2);
    assert_eq!(
        search_public_albums(&pool, "Terbit", 5, now).await?.len(),
        1
    );
    assert_eq!(find_album_sitemap(&pool, now).await?.len(), 2);
    let album_meta: AlbumMetaRecord = find_album_meta(&pool, "album-terbit", now)
        .await?
        .ok_or("missing album meta")?;
    assert!(album_meta.description.chars().count() <= 160);
    assert!(album_meta.description.ends_with('…'));

    let upcoming: Vec<AgendaSummaryDto> = find_upcoming_agendas(&pool, 3, now).await?;
    assert_eq!(upcoming.len(), 2);
    assert_eq!(
        search_public_agendas(&pool, "Masjid", 5, now).await?.len(),
        1
    );
    assert_eq!(find_agenda_sitemap(&pool, now).await?.len(), 2);
    let agenda_meta: AgendaMetaRecord = find_agenda_meta(&pool, "agenda-terbit", now)
        .await?
        .ok_or("missing agenda meta")?;
    assert!(agenda_meta.description.chars().count() <= 160);
    assert!(agenda_meta.description.ends_with('…'));
    Ok(())
}

#[test]
fn gallery_and_agenda_openapi_contains_expected_paths_and_schemas() -> TestResult {
    #[derive(OpenApi)]
    #[openapi(info(title = "Portal Test"))]
    struct RootApi;

    let mut doc = RootApi::openapi();
    merge_openapi(&mut doc);
    let json = serde_json::to_value(&doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    for expected in [
        "/portal/albums",
        "/portal/albums/{id}",
        "/portal/albums/{id}/photos",
        "/portal/albums/{id}/photos/order",
        "/portal/albums/{id}/photos/{photoId}",
        "/portal/albums/{id}/publish",
        "/portal/albums/{id}/unpublish",
        "/portal/public/albums",
        "/portal/public/albums/{slug}",
        "/portal/agenda",
        "/portal/agenda/{id}",
        "/portal/agenda/{id}/publish",
        "/portal/agenda/{id}/unpublish",
        "/portal/agenda/{id}/archive",
        "/portal/agenda/{id}/restore",
        "/portal/public/agenda",
        "/portal/public/agenda/{slug}",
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
        "AlbumSummaryDto",
        "GalleryPhotoDto",
        "PublicGalleryAlbumDetailDto",
        "GalleryAlbumDto",
        "GalleryAlbumListItemDto",
        "GalleryPhotoAdminDto",
        "GalleryAlbumDetailDto",
        "AgendaSummaryDto",
        "AgendaAdminDto",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
