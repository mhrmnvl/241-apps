use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{
    AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, LOCATION, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Method, Request, StatusCode};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::middleware::DEFAULT_BODY_LIMIT_BYTES;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;

use platform_core::profiles::{NameProfile, ProfileLookup};
use portal_service::app::build_router;
use portal_service::clients::school_snapshot::{SchoolSnapshot, SchoolSnapshotPort};
use portal_service::config::PortalConfig;
use portal_service::modules::merge_openapi;
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::{PortalState, S3PresignConfig};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct TempDistDir {
    root: PathBuf,
    dist: PathBuf,
}

impl TempDistDir {
    fn new() -> Result<Self, std::io::Error> {
        let root = std::env::temp_dir().join(format!("portal-dist-test-{}", Uuid::new_v4()));
        let dist = root.join("dist");
        std::fs::create_dir_all(dist.join("assets"))?;
        Ok(Self { root, dist })
    }

    fn dist_path(&self) -> String {
        self.dist.to_string_lossy().into_owned()
    }
}

impl Drop for TempDistDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

const ALL_ADMIN_PERMS: &[&str] = &[
    "portal-posts.read",
    "portal-posts.create",
    "portal-posts.update",
    "portal-posts.publish",
    "portal-posts.delete",
    "portal-categories.read",
    "portal-albums.read",
    "portal-albums.create",
    "portal-albums.update",
    "portal-albums.publish",
    "portal-albums.delete",
    "portal-agendas.read",
    "portal-agendas.create",
    "portal-agendas.update",
    "portal-agendas.publish",
    "portal-agendas.delete",
    "portal-pages.read",
    "portal-pages.create",
    "portal-pages.update",
    "portal-pages.publish",
    "portal-pages.delete",
    "portal-settings.read",
    "portal-settings.update",
];

struct FakeIdentity {
    tokens: HashMap<String, Identity>,
}

impl FakeIdentity {
    fn new(user_id: Uuid) -> Self {
        let mut tokens = HashMap::new();
        tokens.insert(
            "tok-admin".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "editor-portal".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: ALL_ADMIN_PERMS.iter().copied().map(str::to_owned).collect(),
            },
        );
        tokens.insert(
            "tok-read-only".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "reader".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: vec!["portal-settings.read".to_owned()],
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
    names: HashMap<Uuid, String>,
    fail_outage: AtomicBool,
}

impl FakeProfileLookup {
    fn new(user_id: Uuid, name: &str) -> Self {
        let mut names = HashMap::new();
        names.insert(user_id, name.to_owned());
        Self {
            names,
            fail_outage: AtomicBool::new(false),
        }
    }
}

#[async_trait]
impl ProfileLookup<NameProfile> for FakeProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, NameProfile>, AppError> {
        if self.fail_outage.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let mut out = HashMap::new();
        for &id in user_ids {
            if let Some(name) = self.names.get(&id) {
                out.insert(
                    id,
                    NameProfile {
                        is_active: true,
                        avatar_storage_key: None,
                        user_id: id,
                        username: "editor".to_owned(),
                        name: name.clone(),
                    },
                );
            }
        }
        Ok(out)
    }
}

struct NoopSchoolSnapshot;

#[async_trait]
impl SchoolSnapshotPort for NoopSchoolSnapshot {
    async fn get_snapshot(&self) -> SchoolSnapshot {
        SchoolSnapshot {
            identity: None,
            academic: None,
            employee: None,
            student: None,
            synced_at: Timestamp::now(),
        }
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
        (
            "PORTAL_BASE_URL",
            "https://mts241alikhlash.sch.id".to_owned(),
        ),
    ]);
    Ok(PortalConfig::from_env_with(|k| env.get(k).cloned())?)
}

fn build_harness_with_dist(
    pool: PgPool,
    dist_path: Option<String>,
    cache_html: bool,
) -> Result<(Router, PortalState), Box<dyn std::error::Error>> {
    let user_id = Uuid::new_v4();
    let cfg = test_portal_config()?;
    let state = PortalState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(FakeIdentity::new(user_id)),
        audit_log: Arc::new(NoopAudit),
        storage: Arc::new(NoopStorage),
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup: Arc::new(FakeProfileLookup::new(user_id, "Ustadz Ahmad")),
        school_snapshot: Arc::new(NoopSchoolSnapshot),
        public_cache: PublicCache::new(cfg.portal_public_cache_ttl, 512),
        portal_base_url: cfg.portal_base_url,
        portal_dist_path: dist_path.unwrap_or(cfg.portal_dist_path),
        cache_html,
    };
    Ok((build_router(state.clone()), state))
}

fn build_harness(pool: PgPool) -> Result<(Router, PortalState), Box<dyn std::error::Error>> {
    build_harness_with_dist(pool, None, false)
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, HashMap<String, String>, Value), Box<dyn std::error::Error>> {
    let (status, headers, raw) = send_raw(app, method, uri, token, body).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, headers, json))
}

async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, HashMap<String, String>, Vec<u8>), Box<dyn std::error::Error>> {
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
    let mut headers = HashMap::new();
    for (k, v) in resp.headers() {
        if let Ok(val) = v.to_str() {
            headers.insert(k.as_str().to_ascii_lowercase(), val.to_owned());
        }
    }
    let raw = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    Ok((status, headers, raw.to_vec()))
}

async fn insert_test_file(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $2, $3, 'image/jpeg', 1234, $4)",
    )
    .bind(id)
    .bind(format!("{id}.jpg"))
    .bind("cover.jpg")
    .bind(format!("portal/files/Umum/{id}.jpg"))
    .execute(pool)
    .await?;
    Ok(id)
}

async fn first_category_id(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM portal_post_categories WHERE deleted_at IS NULL ORDER BY display_order ASC LIMIT 1",
    )
    .fetch_one(pool)
    .await
}

async fn create_post(
    app: &Router,
    post_type: &str,
    title: &str,
    summary: &str,
    cover_id: Option<Uuid>,
    expires_at: Option<&str>,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let mut payload = json!({
        "type": post_type,
        "title": title,
        "summary": summary,
        "body": format!("<p>{summary}</p>"),
    });
    if let Some(cid) = cover_id {
        payload["coverFileId"] = json!(cid);
        payload["coverAltText"] = json!("Alt cover");
    }
    if let Some(exp) = expires_at {
        payload["expiresAt"] = json!(exp);
    }
    let (status, _, body) = send_json(
        app,
        Method::POST,
        "/portal/posts",
        Some("tok-admin"),
        Some(payload),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let id = body["data"]["id"]
        .as_str()
        .ok_or("missing post id")?
        .to_owned();
    let slug = body["data"]["slug"]
        .as_str()
        .ok_or("missing post slug")?
        .to_owned();
    Ok((id, slug))
}

async fn publish_post(
    app: &Router,
    pool: &PgPool,
    id: &str,
    scheduled_at: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let cat_id = first_category_id(pool).await?;
    let cover_id = insert_test_file(pool).await?;
    let (_, _, detail) = send_json(
        app,
        Method::GET,
        &format!("/portal/posts/{id}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    let version = detail["data"]["version"]
        .as_i64()
        .ok_or("missing version")?;
    let mut patch = json!({
        "version": version,
        "categoryId": cat_id,
    });
    if detail["data"]["coverFileId"].is_null() {
        patch["coverFileId"] = json!(cover_id);
        patch["coverAltText"] = json!("Alt");
    }
    let (st_u, _, upd) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/posts/{id}"),
        Some("tok-admin"),
        Some(patch),
    )
    .await?;
    assert_eq!(st_u, StatusCode::OK);
    let next_ver = upd["data"]["version"]
        .as_i64()
        .ok_or("missing upd version")?;
    let mut pub_body = json!({ "version": next_ver });
    if let Some(sched) = scheduled_at {
        pub_body["scheduledAt"] = json!(sched);
    }
    let (st_p, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-admin"),
        Some(pub_body),
    )
    .await?;
    assert_eq!(st_p, StatusCode::OK);
    Ok(())
}

async fn create_agenda(
    app: &Router,
    title: &str,
    location: &str,
    start_offset_hours: i64,
    cover_id: Option<Uuid>,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let now = Timestamp::now();
    let start = (now + SignedDuration::from_hours(start_offset_hours)).to_string();
    let end = (now + SignedDuration::from_hours(start_offset_hours + 2)).to_string();
    let mut payload = json!({
        "title": title,
        "description": format!("<p>Deskripsi {title}</p>"),
        "startTime": start,
        "endTime": end,
        "location": location,
    });
    if let Some(cid) = cover_id {
        payload["coverFileId"] = json!(cid);
    }
    let (st, _, body) = send_json(
        app,
        Method::POST,
        "/portal/agenda",
        Some("tok-admin"),
        Some(payload),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    Ok((
        body["data"]["id"].as_str().ok_or("agenda id")?.to_owned(),
        body["data"]["slug"]
            .as_str()
            .ok_or("agenda slug")?
            .to_owned(),
    ))
}

async fn publish_agenda(
    app: &Router,
    id: &str,
    scheduled_at: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut body = json!({ "version": 0 });
    if let Some(sched) = scheduled_at {
        body["scheduledAt"] = json!(sched);
    }
    let (st, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/agenda/{id}/publish"),
        Some("tok-admin"),
        Some(body),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    Ok(())
}

async fn create_album_with_photo(
    app: &Router,
    pool: &PgPool,
    title: &str,
    description: Option<&str>,
    cover_id: Option<Uuid>,
) -> Result<(String, String, Uuid), Box<dyn std::error::Error>> {
    let mut payload = json!({
        "title": title,
        "eventDate": "2026-12-01",
    });
    if let Some(desc) = description {
        payload["description"] = json!(desc);
    }
    if let Some(cid) = cover_id {
        payload["coverFileId"] = json!(cid);
    }
    let (st, _, body) = send_json(
        app,
        Method::POST,
        "/portal/albums",
        Some("tok-admin"),
        Some(payload),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let album_id = body["data"]["id"].as_str().ok_or("album id")?.to_owned();
    let slug = body["data"]["slug"]
        .as_str()
        .ok_or("album slug")?
        .to_owned();
    let photo_file_id = insert_test_file(pool).await?;
    let (st_ph, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{album_id}/photos"),
        Some("tok-admin"),
        Some(json!({ "fileId": photo_file_id, "altText": "Foto kegiatan" })),
    )
    .await?;
    assert_eq!(st_ph, StatusCode::CREATED);
    Ok((album_id, slug, photo_file_id))
}

async fn publish_album(
    app: &Router,
    id: &str,
    scheduled_at: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut body = json!({ "version": 0 });
    if let Some(sched) = scheduled_at {
        body["scheduledAt"] = json!(sched);
    }
    let (st, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{id}/publish"),
        Some("tok-admin"),
        Some(body),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    Ok(())
}

async fn create_page(
    app: &Router,
    title: &str,
    body_html: &str,
    meta_desc: Option<&str>,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let mut payload = json!({ "title": title, "body": body_html });
    if let Some(desc) = meta_desc {
        payload["metaDescription"] = json!(desc);
    }
    let (st, _, res) = send_json(
        app,
        Method::POST,
        "/portal/pages",
        Some("tok-admin"),
        Some(payload),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    Ok((
        res["data"]["id"].as_str().ok_or("page id")?.to_owned(),
        res["data"]["slug"].as_str().ok_or("page slug")?.to_owned(),
    ))
}

async fn publish_page(app: &Router, id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (st, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/pages/{id}/publish"),
        Some("tok-admin"),
        Some(json!({ "version": 0 })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    Ok(())
}

fn assert_homepage_schemas(schemas: &serde_json::Map<String, Value>) -> TestResult {
    for schema in [
        "HomepageSectionSettingDto",
        "UpdateHomepageSectionInput",
        "HomepageSectionKind",
        "HomepageSectionDto",
        "HomepageResponseDto",
        "PublicSearchResponseDto",
        "PageMetaDto",
        "PageMetaType",
        "SitemapEntryDto",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    let one_of = schemas["HomepageSectionDto"]["properties"]["items"]["items"]["oneOf"]
        .as_array()
        .ok_or("missing HomepageSectionDto.properties.items.items.oneOf")?;
    let refs: Vec<&str> = one_of
        .iter()
        .filter_map(|v| v.get("$ref").and_then(Value::as_str))
        .collect();
    assert_eq!(refs.len(), 3);
    assert!(refs.contains(&"#/components/schemas/PostSummaryDto"));
    assert!(refs.contains(&"#/components/schemas/AgendaSummaryDto"));
    assert!(refs.contains(&"#/components/schemas/AlbumSummaryDto"));
    Ok(())
}

#[test]
fn homepage_openapi_oneof_and_excludes_crawler_routes() -> TestResult {
    #[derive(OpenApi)]
    #[openapi(info(title = "Portal Test"))]
    struct RootApi;

    let mut doc = RootApi::openapi();
    merge_openapi(&mut doc);
    let json = serde_json::to_value(&doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    for expected in [
        "/portal/homepage/sections",
        "/portal/homepage/sections/{key}",
        "/portal/public/homepage",
        "/portal/public/search",
        "/portal/public/meta",
        "/portal/public/sitemap",
    ] {
        assert!(
            paths.contains_key(expected),
            "missing OpenAPI path {expected}"
        );
    }
    for excluded in ["/sitemap.xml", "/robots.txt", "/", "/{*path}"] {
        assert!(
            !paths.contains_key(excluded),
            "crawler route {excluded} must not be in OpenAPI"
        );
    }

    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    assert_homepage_schemas(schemas)
}

async fn assert_homepage_section_auth(app: &Router) -> TestResult {
    let (s401, _, _) = send_json(app, Method::GET, "/portal/homepage/sections", None, None).await?;
    assert_eq!(s401, StatusCode::UNAUTHORIZED);
    let (s403, _, _) = send_json(
        app,
        Method::GET,
        "/portal/homepage/sections",
        Some("tok-none"),
        None,
    )
    .await?;
    assert_eq!(s403, StatusCode::FORBIDDEN);
    let (s_ro_get, _, _) = send_json(
        app,
        Method::GET,
        "/portal/homepage/sections",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(s_ro_get, StatusCode::OK);
    let (s_ro_patch, _, _) = send_json(
        app,
        Method::PATCH,
        "/portal/homepage/sections/berita",
        Some("tok-read-only"),
        Some(json!({ "itemCount": 2 })),
    )
    .await?;
    assert_eq!(s_ro_patch, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn homepage_sections_admin_and_public_oneof_aggregation(pool: PgPool) -> TestResult {
    let (app, _) = build_harness(pool.clone())?;
    assert_homepage_section_auth(&app).await?;

    let (st_bad_low, _, _) = send_json(
        &app,
        Method::PATCH,
        "/portal/homepage/sections/berita",
        Some("tok-admin"),
        Some(json!({ "itemCount": 0 })),
    )
    .await?;
    assert_eq!(st_bad_low, StatusCode::BAD_REQUEST);
    let (st_bad_high, _, _) = send_json(
        &app,
        Method::PATCH,
        "/portal/homepage/sections/berita",
        Some("tok-admin"),
        Some(json!({ "itemCount": 13 })),
    )
    .await?;
    assert_eq!(st_bad_high, StatusCode::BAD_REQUEST);
    let (st_missing, _, _) = send_json(
        &app,
        Method::PATCH,
        "/portal/homepage/sections/unknown",
        Some("tok-admin"),
        Some(json!({ "itemCount": 2 })),
    )
    .await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);

    for i in 1..=3 {
        let (pid, _) = create_post(
            &app,
            "BERITA",
            &format!("Berita {i}"),
            "Ringkasan",
            None,
            None,
        )
        .await?;
        publish_post(&app, &pool, &pid, None).await?;
    }
    let active_exp = (Timestamp::now() + SignedDuration::from_hours(24 * (2))).to_string();
    let past_exp = (Timestamp::now() - SignedDuration::from_hours(2)).to_string();
    let (p_act, _) = create_post(
        &app,
        "PENGUMUMAN",
        "Pengumuman Aktif",
        "Isi aktif",
        None,
        Some(&active_exp),
    )
    .await?;
    publish_post(&app, &pool, &p_act, None).await?;
    let (p_exp, _) = create_post(
        &app,
        "PENGUMUMAN",
        "Pengumuman Kedaluwarsa",
        "Isi lewat",
        None,
        Some(&past_exp),
    )
    .await?;
    publish_post(&app, &pool, &p_exp, None).await?;

    let (ag_up, _) = create_agenda(&app, "Agenda Mendatang", "Aula", 12, None).await?;
    publish_agenda(&app, &ag_up, None).await?;
    let (ag_past, _) = create_agenda(&app, "Agenda Lampau", "Aula", -24, None).await?;
    publish_agenda(&app, &ag_past, None).await?;

    let (al_id, _, _) = create_album_with_photo(&app, &pool, "Album Kegiatan", None, None).await?;
    publish_album(&app, &al_id, None).await?;

    let (st_hp, _, hp) =
        send_json(&app, Method::GET, "/portal/public/homepage", None, None).await?;
    assert_eq!(st_hp, StatusCode::OK);
    let sections = hp["data"]["sections"]
        .as_array()
        .ok_or("missing sections")?;
    assert_eq!(sections.len(), 4);
    assert_eq!(sections[0]["key"], "berita");
    assert_eq!(sections[0]["kind"], "post");
    assert_eq!(sections[0]["items"].as_array().map(Vec::len), Some(3));
    assert_eq!(sections[1]["key"], "pengumuman");
    assert_eq!(sections[1]["kind"], "post");
    assert_eq!(sections[1]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(sections[1]["items"][0]["title"], "Pengumuman Aktif");
    assert_eq!(sections[2]["key"], "agenda");
    assert_eq!(sections[2]["kind"], "agenda");
    assert_eq!(sections[2]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(sections[2]["items"][0]["title"], "Agenda Mendatang");
    assert_eq!(sections[3]["key"], "galeri");
    assert_eq!(sections[3]["kind"], "album");
    assert_eq!(sections[3]["items"].as_array().map(Vec::len), Some(1));

    let (st_p1, _, _) = send_json(
        &app,
        Method::PATCH,
        "/portal/homepage/sections/berita",
        Some("tok-admin"),
        Some(json!({ "itemCount": 2 })),
    )
    .await?;
    assert_eq!(st_p1, StatusCode::OK);
    let (st_p2, _, _) = send_json(
        &app,
        Method::PATCH,
        "/portal/homepage/sections/pengumuman",
        Some("tok-admin"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_p2, StatusCode::OK);

    let (st_hp2, _, hp2) =
        send_json(&app, Method::GET, "/portal/public/homepage", None, None).await?;
    assert_eq!(st_hp2, StatusCode::OK);
    let sec2 = hp2["data"]["sections"].as_array().ok_or("missing sec2")?;
    assert_eq!(sec2.len(), 3);
    assert_eq!(sec2[0]["key"], "berita");
    assert_eq!(sec2[0]["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(sec2[1]["key"], "agenda");
    assert_eq!(sec2[2]["key"], "galeri");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn homepage_section_query_error_degrades_gracefully(pool: PgPool) -> TestResult {
    let (app, _) = build_harness(pool.clone())?;
    let (pid, _) = create_post(&app, "BERITA", "Berita Sehat", "Ringkasan", None, None).await?;
    publish_post(&app, &pool, &pid, None).await?;

    sqlx::query("ALTER TABLE portal_gallery_albums RENAME TO portal_gallery_albums_tmp")
        .execute(&pool)
        .await?;

    let (st, _, hp) = send_json(&app, Method::GET, "/portal/public/homepage", None, None).await?;
    assert_eq!(st, StatusCode::OK);
    let sections = hp["data"]["sections"]
        .as_array()
        .ok_or("missing sections")?;
    assert_eq!(sections.len(), 4);
    assert_eq!(sections[0]["key"], "berita");
    assert_eq!(sections[0]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(sections[3]["key"], "galeri");
    assert_eq!(sections[3]["kind"], "album");
    assert_eq!(sections[3]["items"].as_array().map(Vec::len), Some(0));

    sqlx::query("ALTER TABLE portal_gallery_albums_tmp RENAME TO portal_gallery_albums")
        .execute(&pool)
        .await?;
    Ok(())
}

async fn create_renamed_post(
    app: &Router,
    pool: &PgPool,
    cover_id: Uuid,
) -> Result<String, Box<dyn std::error::Error>> {
    let (post_id, _) = create_post(
        app,
        "BERITA",
        "Judul Awal Lama",
        "Ringkasan",
        Some(cover_id),
        None,
    )
    .await?;
    publish_post(app, pool, &post_id, None).await?;
    let (_, _, post_detail) = send_json(
        app,
        Method::GET,
        &format!("/portal/posts/{post_id}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    let post_ver = post_detail["data"]["version"].as_i64().ok_or("post ver")?;
    let (st_ren, _, ren_res) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/posts/{post_id}"),
        Some("tok-admin"),
        Some(json!({ "version": post_ver, "slug": "judul-baru-kini" })),
    )
    .await?;
    assert_eq!(st_ren, StatusCode::OK);
    Ok(ren_res["data"]["slug"]
        .as_str()
        .ok_or("new slug")?
        .to_owned())
}

async fn seed_khataman_posts(
    app: &Router,
    pool: &PgPool,
    cover_id: Uuid,
) -> Result<String, Box<dyn std::error::Error>> {
    for i in 1..=6 {
        let (pid, _) = create_post(
            app,
            "BERITA",
            &format!("Khataman Gelombang {i}"),
            "Ringkasan khataman",
            None,
            None,
        )
        .await?;
        publish_post(app, pool, &pid, None).await?;
    }
    let expired_at = (Timestamp::now() - SignedDuration::from_hours(3)).to_string();
    let (p_exp_id, p_exp_slug) = create_post(
        app,
        "PENGUMUMAN",
        "Khataman Pengumuman Arsip",
        "Info khataman lama",
        Some(cover_id),
        Some(&expired_at),
    )
    .await?;
    publish_post(app, pool, &p_exp_id, None).await?;
    Ok(p_exp_slug)
}

async fn seed_discovery_fixtures(
    app: &Router,
    pool: &PgPool,
) -> Result<(Uuid, String, String, String, String, String), Box<dyn std::error::Error>> {
    let cover_id = insert_test_file(pool).await?;
    let p_exp_slug = seed_khataman_posts(app, pool, cover_id).await?;
    let new_post_slug = create_renamed_post(app, pool, cover_id).await?;
    let (agenda_id, agenda_slug) =
        create_agenda(app, "Agenda Rapat", "Masjid Khataman", 6, Some(cover_id)).await?;
    publish_agenda(app, &agenda_id, None).await?;
    let (album_id, album_slug, _) = create_album_with_photo(
        app,
        pool,
        "Galeri Tahunan",
        Some("Dokumentasi khataman"),
        Some(cover_id),
    )
    .await?;
    publish_album(app, &album_id, None).await?;
    let (page_id, page_slug) = create_page(
        app,
        "Program Khataman",
        "<p>Panduan lengkap program khataman siswa madrasah.</p>",
        None,
    )
    .await?;
    publish_page(app, &page_id).await?;
    Ok((
        cover_id,
        p_exp_slug,
        new_post_slug,
        agenda_slug,
        album_slug,
        page_slug,
    ))
}

#[sqlx::test(migrations = "./migrations")]
async fn public_search_meta_and_sitemap_contracts(pool: PgPool) -> TestResult {
    let (app, _) = build_harness(pool.clone())?;
    let (cover_id, p_exp_slug, new_post_slug, ag_slug, al_slug, pg_slug) =
        seed_discovery_fixtures(&app, &pool).await?;

    let (st_short, _, short_res) = send_json(
        &app,
        Method::GET,
        "/portal/public/search?search=%20a%20",
        None,
        None,
    )
    .await?;
    assert_eq!(st_short, StatusCode::OK);
    for grp in ["posts", "pages", "agendas", "albums"] {
        assert_eq!(short_res["data"][grp].as_array().map(Vec::len), Some(0));
    }
    let long_q = "x".repeat(101);
    let (st_long, _, _) = send_json(
        &app,
        Method::GET,
        &format!("/portal/public/search?search={long_q}"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_long, StatusCode::BAD_REQUEST);

    let (st_search, _, search_res) = send_json(
        &app,
        Method::GET,
        "/portal/public/search?search=Khataman",
        None,
        None,
    )
    .await?;
    assert_eq!(st_search, StatusCode::OK);
    assert_eq!(
        search_res["data"]["posts"].as_array().map(Vec::len),
        Some(5)
    );
    assert_eq!(
        search_res["data"]["pages"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        search_res["data"]["agendas"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        search_res["data"]["albums"].as_array().map(Vec::len),
        Some(1)
    );

    for static_path in [
        "/",
        "/berita",
        "/artikel",
        "/pengumuman",
        "/agenda",
        "/galeri",
    ] {
        let uri = if static_path == "/" {
            "/portal/public/meta".to_owned()
        } else {
            format!("/portal/public/meta?path={static_path}")
        };
        let (st_m, _, m) = send_json(&app, Method::GET, &uri, None, None).await?;
        assert_eq!(st_m, StatusCode::OK);
        assert_eq!(m["data"]["title"], "MTs Persis 241 Al-Ikhlash");
        assert_eq!(m["data"]["type"], "website");
        assert!(m["data"]["imageUrl"].is_null());
        assert!(m["data"]["publishedAt"].is_null());
        assert_eq!(
            m["data"]["canonicalUrl"],
            format!("https://mts241alikhlash.sch.id{static_path}")
        );
    }

    let expected_img =
        format!("https://mts241alikhlash.sch.id/portal/public/media/{cover_id}?variant=preview");
    for detail_path in [
        format!("/berita/{new_post_slug}"),
        format!("/pengumuman/{p_exp_slug}"),
        format!("/agenda/{ag_slug}"),
        format!("/galeri/{al_slug}"),
    ] {
        let (st_d, _, d) = send_json(
            &app,
            Method::GET,
            &format!("/portal/public/meta?path={detail_path}"),
            None,
            None,
        )
        .await?;
        assert_eq!(st_d, StatusCode::OK);
        assert_eq!(d["data"]["type"], "article");
        assert_eq!(d["data"]["imageUrl"], expected_img);
        assert!(d["data"]["publishedAt"].is_string());
    }

    let (st_pg_meta, _, pg_meta) = send_json(
        &app,
        Method::GET,
        &format!("/portal/public/meta?path=/{pg_slug}"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_pg_meta, StatusCode::OK);
    assert_eq!(pg_meta["data"]["type"], "article");
    assert!(pg_meta["data"]["imageUrl"].is_null());

    let (st_hist, _, _) = send_json(
        &app,
        Method::GET,
        "/portal/public/meta?path=/berita/judul-awal-lama",
        None,
        None,
    )
    .await?;
    assert_eq!(st_hist, StatusCode::NOT_FOUND);

    let (st_sm, _, sm) = send_json(&app, Method::GET, "/portal/public/sitemap", None, None).await?;
    assert_eq!(st_sm, StatusCode::OK);
    let entries = sm["data"].as_array().ok_or("missing sitemap array")?;
    let paths: Vec<&str> = entries.iter().filter_map(|e| e["path"].as_str()).collect();
    for expected in [
        "/",
        "/berita",
        "/artikel",
        "/pengumuman",
        "/agenda",
        "/galeri",
        &format!("/pengumuman/{p_exp_slug}"),
        &format!("/berita/{new_post_slug}"),
        &format!("/agenda/{ag_slug}"),
        &format!("/galeri/{al_slug}"),
        &format!("/{pg_slug}"),
    ] {
        assert!(paths.contains(&expected), "missing sitemap path {expected}");
    }
    Ok(())
}

#[cfg(unix)]
fn create_escape_symlink(dist: &Path, root: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(root.join("outside.txt"), dist.join("leak.txt"))
}

#[cfg(not(unix))]
fn create_escape_symlink(_dist: &Path, _root: &Path) -> std::io::Result<()> {
    Ok(())
}

async fn assert_api_prefix_json_404(app: &Router) -> TestResult {
    for (method, uri) in [
        (Method::GET, "/portal/nope"),
        (Method::GET, "/portal"),
        (Method::GET, "/files/nested/nope"),
        (Method::GET, "/api/nope"),
        (Method::GET, "/auth/nope"),
        (Method::GET, "/docs/nope"),
        (Method::GET, "/health/nope"),
        (Method::GET, "/%70ortal/missing"),
        (Method::GET, "/portal%2Fmissing"),
        (Method::GET, "/%61pi/missing"),
        (Method::POST, "/portal/nope"),
    ] {
        let (st, hdrs, json) = send_json(app, method, uri, None, None).await?;
        assert_eq!(st, StatusCode::NOT_FOUND, "expected 404 for {uri}");
        assert_eq!(json["statusCode"], 404);
        assert_eq!(json["code"], "ENDPOINT_NOT_FOUND");
        assert!(
            hdrs.get(CONTENT_TYPE.as_str())
                .is_some_and(|v| v.contains("application/json")),
            "expected JSON 404 for {uri}"
        );
    }
    let (st_files, _, _) = send_raw(app, Method::GET, "/files/nope", None, None).await?;
    assert_eq!(st_files, StatusCode::METHOD_NOT_ALLOWED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn crawler_xml_robots_spa_meta_injection_and_path_traversal_guard(
    pool: PgPool,
) -> TestResult {
    let temp = TempDistDir::new()?;
    std::fs::write(
        temp.dist.join("index.html"),
        "<!doctype html><html><head><!-- speckit:meta:start -->OLD<!-- speckit:meta:end --></head><body><div id=\"app\"></div></body></html>",
    )?;
    std::fs::write(
        temp.dist.join("assets").join("app.js"),
        "console.log('ok');",
    )?;
    std::fs::write(temp.root.join("outside.txt"), "SECRET_OUTSIDE")?;
    create_escape_symlink(&temp.dist, &temp.root)?;

    let (app, _) = build_harness_with_dist(pool.clone(), Some(temp.dist_path()), true)?;
    let cover_id = insert_test_file(&pool).await?;
    let (pid, slug) = create_post(
        &app,
        "BERITA",
        "Berita & \"Unggulan\" <2026> 'Persis'",
        "Ringkasan <aman> & \"bersih\" 'oke'",
        Some(cover_id),
        None,
    )
    .await?;
    publish_post(&app, &pool, &pid, None).await?;

    let (st_xml, hdr_xml, raw_xml) =
        send_raw(&app, Method::GET, "/sitemap.xml", None, None).await?;
    assert_eq!(st_xml, StatusCode::OK);
    assert_eq!(
        hdr_xml.get(CONTENT_TYPE.as_str()).map(String::as_str),
        Some("application/xml; charset=utf-8")
    );
    let xml = String::from_utf8(raw_xml)?;
    assert!(xml.contains("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">"));
    assert!(xml.contains(&format!(
        "<loc>https://mts241alikhlash.sch.id/berita/{slug}</loc>"
    )));

    let (st_rob, hdr_rob, raw_rob) = send_raw(&app, Method::GET, "/robots.txt", None, None).await?;
    assert_eq!(st_rob, StatusCode::OK);
    assert_eq!(
        hdr_rob.get(CONTENT_TYPE.as_str()).map(String::as_str),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(
        String::from_utf8(raw_rob)?,
        "User-agent: *\nAllow: /\nDisallow: /admin/\nDisallow: /login\n\nSitemap: https://mts241alikhlash.sch.id/sitemap.xml\n"
    );

    let (st_detail, hdr_detail, raw_detail) =
        send_raw(&app, Method::GET, &format!("/berita/{slug}"), None, None).await?;
    assert_eq!(st_detail, StatusCode::OK);
    assert_eq!(
        hdr_detail.get(CONTENT_TYPE.as_str()).map(String::as_str),
        Some("text/html; charset=utf-8")
    );
    let html_detail = String::from_utf8(raw_detail)?;
    assert!(!html_detail.contains("OLD"));
    assert!(html_detail.contains(
        "<title>Berita &amp; &quot;Unggulan&quot; &lt;2026&gt; &#39;Persis&#39;</title>"
    ));
    assert!(
        html_detail.contains("property=\"og:site_name\" content=\"MTs Persis 241 Al-Ikhlash\"")
    );
    assert!(html_detail.contains("property=\"og:type\" content=\"article\""));
    assert!(html_detail.contains(&format!(
        "property=\"og:image\" content=\"https://mts241alikhlash.sch.id/portal/public/media/{cover_id}?variant=preview\""
    )));
    assert!(html_detail.contains("property=\"og:image:width\" content=\"1200\""));
    assert!(html_detail.contains("property=\"og:image:height\" content=\"630\""));
    assert!(html_detail.contains("name=\"twitter:card\" content=\"summary_large_image\""));
    assert!(html_detail.contains("property=\"article:published_time\""));
    assert!(html_detail.contains("rel=\"canonical\""));

    let (st_spa, _, raw_spa) =
        send_raw(&app, Method::GET, "/rute-spa-tidak-ada", None, None).await?;
    assert_eq!(st_spa, StatusCode::OK);
    let html_spa = String::from_utf8(raw_spa)?;
    assert!(html_spa.contains("<title>MTs Persis 241 Al-Ikhlash</title>"));
    assert!(html_spa.contains("name=\"twitter:card\" content=\"summary\""));

    let (st_js, hdr_js, raw_js) = send_raw(&app, Method::GET, "/assets/app.js", None, None).await?;
    assert_eq!(st_js, StatusCode::OK);
    assert_eq!(
        hdr_js
            .get(X_CONTENT_TYPE_OPTIONS.as_str())
            .map(String::as_str),
        Some("nosniff")
    );
    assert!(
        hdr_js
            .get(CONTENT_TYPE.as_str())
            .is_some_and(|v| v.contains("javascript"))
    );
    assert_eq!(String::from_utf8(raw_js)?, "console.log('ok');");

    let (st_idx, _, raw_idx) = send_raw(&app, Method::GET, "/index.html", None, None).await?;
    assert_eq!(st_idx, StatusCode::OK);
    assert!(!String::from_utf8(raw_idx)?.contains("OLD"));

    std::fs::write(temp.dist.join("index.html"), "<html>MODIFIED</html>")?;
    let (st_cached, _, raw_cached) = send_raw(&app, Method::GET, "/", None, None).await?;
    assert_eq!(st_cached, StatusCode::OK);
    assert!(!String::from_utf8(raw_cached)?.contains("MODIFIED"));

    for trav in [
        "/../../outside.txt",
        "/%2e%2e/outside.txt",
        "/leak.txt",
        "/bad\\path",
    ] {
        let (st_t, _, raw_t) = send_raw(&app, Method::GET, trav, None, None).await?;
        assert_eq!(
            st_t,
            StatusCode::NOT_FOUND,
            "traversal {trav} must return 404"
        );
        assert!(!String::from_utf8_lossy(&raw_t).contains("SECRET_OUTSIDE"));
    }

    assert_api_prefix_json_404(&app).await?;

    let (st_405, _, _) = send_raw(&app, Method::POST, "/berita/apa-saja", None, None).await?;
    assert_eq!(st_405, StatusCode::METHOD_NOT_ALLOWED);

    let big = vec![b'a'; DEFAULT_BODY_LIMIT_BYTES + 128];
    let resp_413 = app
        .clone()
        .oneshot(
            Request::post("/sitemap.xml")
                .header(CONTENT_LENGTH, big.len())
                .body(Body::from(big))?,
        )
        .await?;
    assert_eq!(resp_413.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let (app_no_dist, _) = build_harness_with_dist(
        pool,
        Some(temp.root.join("missing").to_string_lossy().into_owned()),
        false,
    )?;
    let (st_missing_html, _, _) = send_raw(&app_no_dist, Method::GET, "/", None, None).await?;
    assert_eq!(st_missing_html, StatusCode::NOT_FOUND);
    Ok(())
}

#[derive(Clone, Copy)]
enum VisState {
    Draft,
    Scheduled,
    Archived,
    Deleted,
    Published,
}

impl VisState {
    fn tag(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Scheduled => "SCHED",
            Self::Archived => "ARCH",
            Self::Deleted => "DEL",
            Self::Published => "PUB",
        }
    }

    fn is_visible(self) -> bool {
        matches!(self, Self::Published)
    }

    fn all() -> [Self; 5] {
        [
            Self::Draft,
            Self::Scheduled,
            Self::Archived,
            Self::Deleted,
            Self::Published,
        ]
    }
}

struct VisibilityItem {
    marker: String,
    detail_path: String,
    meta_path: String,
    file_id: Uuid,
    should_be_visible: bool,
}

async fn apply_post_state(
    app: &Router,
    pool: &PgPool,
    id: &str,
    state: VisState,
    future: &str,
) -> TestResult {
    match state {
        VisState::Draft => {}
        VisState::Scheduled => publish_post(app, pool, id, Some(future)).await?,
        VisState::Archived => {
            publish_post(app, pool, id, None).await?;
            let (st, _, _) = send_json(
                app,
                Method::POST,
                &format!("/portal/posts/{id}/archive"),
                Some("tok-admin"),
                Some(json!({ "version": 2 })),
            )
            .await?;
            assert_eq!(st, StatusCode::OK);
        }
        VisState::Deleted => {
            publish_post(app, pool, id, None).await?;
            let (st, _, _) = send_json(
                app,
                Method::DELETE,
                &format!("/portal/posts/{id}"),
                Some("tok-admin"),
                None,
            )
            .await?;
            assert_eq!(st, StatusCode::NO_CONTENT);
        }
        VisState::Published => publish_post(app, pool, id, None).await?,
    }
    Ok(())
}

async fn seed_post_states(
    app: &Router,
    pool: &PgPool,
    post_type: &str,
    prefix: &str,
    items: &mut Vec<VisibilityItem>,
) -> TestResult {
    let path_seg = post_type.to_ascii_lowercase();
    let future = (Timestamp::now() + SignedDuration::from_hours(24 * (2))).to_string();
    for state in VisState::all() {
        let marker = format!("VIS_{prefix}_{}", state.tag());
        let file_id = insert_test_file(pool).await?;
        let (id, slug) = create_post(app, post_type, &marker, &marker, Some(file_id), None).await?;
        apply_post_state(app, pool, &id, state, &future).await?;
        items.push(VisibilityItem {
            marker,
            detail_path: format!("/portal/public/posts/{path_seg}/{slug}"),
            meta_path: format!("/{path_seg}/{slug}"),
            file_id,
            should_be_visible: state.is_visible(),
        });
    }
    Ok(())
}

async fn apply_agenda_state(app: &Router, id: &str, state: VisState, future: &str) -> TestResult {
    match state {
        VisState::Draft => {}
        VisState::Scheduled => publish_agenda(app, id, Some(future)).await?,
        VisState::Archived => {
            publish_agenda(app, id, None).await?;
            let (st, _, _) = send_json(
                app,
                Method::POST,
                &format!("/portal/agenda/{id}/archive"),
                Some("tok-admin"),
                Some(json!({ "version": 1 })),
            )
            .await?;
            assert_eq!(st, StatusCode::OK);
        }
        VisState::Deleted => {
            publish_agenda(app, id, None).await?;
            let (st, _, _) = send_json(
                app,
                Method::DELETE,
                &format!("/portal/agenda/{id}"),
                Some("tok-admin"),
                None,
            )
            .await?;
            assert_eq!(st, StatusCode::NO_CONTENT);
        }
        VisState::Published => publish_agenda(app, id, None).await?,
    }
    Ok(())
}

async fn seed_agenda_states(
    app: &Router,
    pool: &PgPool,
    items: &mut Vec<VisibilityItem>,
) -> TestResult {
    let future = (Timestamp::now() + SignedDuration::from_hours(24 * (2))).to_string();
    for state in VisState::all() {
        let marker = format!("VIS_AGENDA_{}", state.tag());
        let file_id = insert_test_file(pool).await?;
        let (id, slug) = create_agenda(app, &marker, &marker, 10, Some(file_id)).await?;
        apply_agenda_state(app, &id, state, &future).await?;
        items.push(VisibilityItem {
            marker,
            detail_path: format!("/portal/public/agenda/{slug}"),
            meta_path: format!("/agenda/{slug}"),
            file_id,
            should_be_visible: state.is_visible(),
        });
    }
    Ok(())
}

async fn apply_album_state(
    app: &Router,
    pool: &PgPool,
    id: &str,
    state: VisState,
    future: &str,
) -> TestResult {
    match state {
        VisState::Draft => {}
        VisState::Scheduled => publish_album(app, id, Some(future)).await?,
        VisState::Archived => {
            publish_album(app, id, None).await?;
            sqlx::query("UPDATE portal_gallery_albums SET status = 'ARCHIVED' WHERE id = $1::uuid")
                .bind(id)
                .execute(pool)
                .await?;
        }
        VisState::Deleted => {
            publish_album(app, id, None).await?;
            let (st, _, _) = send_json(
                app,
                Method::DELETE,
                &format!("/portal/albums/{id}"),
                Some("tok-admin"),
                None,
            )
            .await?;
            assert_eq!(st, StatusCode::NO_CONTENT);
        }
        VisState::Published => publish_album(app, id, None).await?,
    }
    Ok(())
}

async fn seed_album_states(
    app: &Router,
    pool: &PgPool,
    items: &mut Vec<VisibilityItem>,
) -> TestResult {
    let future = (Timestamp::now() + SignedDuration::from_hours(24 * (2))).to_string();
    for state in VisState::all() {
        let marker = format!("VIS_ALBUM_{}", state.tag());
        let cover_id = insert_test_file(pool).await?;
        let (id, slug, _) =
            create_album_with_photo(app, pool, &marker, Some(&marker), Some(cover_id)).await?;
        apply_album_state(app, pool, &id, state, &future).await?;
        items.push(VisibilityItem {
            marker,
            detail_path: format!("/portal/public/albums/{slug}"),
            meta_path: format!("/galeri/{slug}"),
            file_id: cover_id,
            should_be_visible: state.is_visible(),
        });
    }
    Ok(())
}

async fn apply_page_state(app: &Router, pool: &PgPool, id: &str, state: VisState) -> TestResult {
    match state {
        VisState::Draft => {}
        VisState::Scheduled => {
            publish_page(app, id).await?;
            sqlx::query(
                "UPDATE portal_pages SET status = 'SCHEDULED', published_at = now() + INTERVAL '2 days' WHERE id = $1::uuid",
            )
            .bind(id)
            .execute(pool)
            .await?;
        }
        VisState::Archived => {
            publish_page(app, id).await?;
            sqlx::query("UPDATE portal_pages SET status = 'ARCHIVED' WHERE id = $1::uuid")
                .bind(id)
                .execute(pool)
                .await?;
        }
        VisState::Deleted => {
            publish_page(app, id).await?;
            let (st, _, _) = send_json(
                app,
                Method::DELETE,
                &format!("/portal/pages/{id}"),
                Some("tok-admin"),
                None,
            )
            .await?;
            assert_eq!(st, StatusCode::NO_CONTENT);
        }
        VisState::Published => publish_page(app, id).await?,
    }
    Ok(())
}

async fn seed_page_states(
    app: &Router,
    pool: &PgPool,
    items: &mut Vec<VisibilityItem>,
) -> TestResult {
    for state in VisState::all() {
        let marker = format!("VIS_PAGE_{}", state.tag());
        let file_id = insert_test_file(pool).await?;
        let body_html =
            format!("<p>{marker}</p><img src=\"/portal/public/media/{file_id}\" alt=\"x\">");
        let (id, slug) = create_page(app, &marker, &body_html, Some(&marker)).await?;
        let (st_nav, _, _) = send_json(
            app,
            Method::POST,
            "/portal/navigation",
            Some("tok-admin"),
            Some(json!({ "label": marker, "pageId": id })),
        )
        .await?;
        assert_eq!(st_nav, StatusCode::CREATED);
        apply_page_state(app, pool, &id, state).await?;
        items.push(VisibilityItem {
            marker,
            detail_path: format!("/portal/public/pages/{slug}"),
            meta_path: format!("/{slug}"),
            file_id,
            should_be_visible: state.is_visible(),
        });
    }
    Ok(())
}

fn assert_item_visible(
    item: &VisibilityItem,
    statuses: (StatusCode, StatusCode, StatusCode),
    has_location: bool,
    search_str: &str,
    sitemap_paths: &[&str],
    sitemap_xml: &str,
    nav_labels: &[&str],
) {
    assert_eq!(statuses.0, StatusCode::OK, "visible {}", item.detail_path);
    assert_eq!(statuses.1, StatusCode::OK, "visible {}", item.meta_path);
    assert_eq!(statuses.2, StatusCode::FOUND, "visible {}", item.file_id);
    assert!(has_location);
    assert!(search_str.contains(&item.marker));
    assert!(sitemap_paths.contains(&item.meta_path.as_str()));
    assert!(sitemap_xml.contains(&item.meta_path));
    if item.marker.starts_with("VIS_PAGE_") {
        assert!(nav_labels.contains(&item.marker.as_str()));
    }
}

fn assert_item_hidden(
    item: &VisibilityItem,
    statuses: (StatusCode, StatusCode, StatusCode),
    search_str: &str,
    sitemap_paths: &[&str],
    sitemap_xml: &str,
    homepage_json: &str,
    nav_labels: &[&str],
) {
    assert_eq!(
        statuses.0,
        StatusCode::NOT_FOUND,
        "leaked {}",
        item.detail_path
    );
    assert_eq!(
        statuses.1,
        StatusCode::NOT_FOUND,
        "leaked {}",
        item.meta_path
    );
    assert_eq!(statuses.2, StatusCode::NOT_FOUND, "leaked {}", item.file_id);
    assert!(!search_str.contains(&item.marker));
    assert!(!sitemap_paths.contains(&item.meta_path.as_str()));
    assert!(!sitemap_xml.contains(&item.meta_path));
    assert!(!homepage_json.contains(&item.marker));
    assert!(!nav_labels.contains(&item.marker.as_str()));
}

async fn fetch_item_probes(
    app: &Router,
    item: &VisibilityItem,
) -> Result<(StatusCode, StatusCode, StatusCode, bool, String), Box<dyn std::error::Error>> {
    let (st_det, _, _) = send_json(app, Method::GET, &item.detail_path, None, None).await?;
    let (st_meta, _, _) = send_json(
        app,
        Method::GET,
        &format!("/portal/public/meta?path={}", item.meta_path),
        None,
        None,
    )
    .await?;
    let (st_med, hdr_med, _) = send_json(
        app,
        Method::GET,
        &format!("/portal/public/media/{}", item.file_id),
        None,
        None,
    )
    .await?;
    let (st_s, _, s_res) = send_json(
        app,
        Method::GET,
        &format!("/portal/public/search?search={}", item.marker),
        None,
        None,
    )
    .await?;
    assert_eq!(st_s, StatusCode::OK);
    Ok((
        st_det,
        st_meta,
        st_med,
        hdr_med.contains_key(LOCATION.as_str()),
        s_res.to_string(),
    ))
}

async fn assert_visibility_item(
    app: &Router,
    item: &VisibilityItem,
    sitemap_paths: &[&str],
    sitemap_xml: &str,
    homepage_json: &str,
    nav_labels: &[&str],
) -> TestResult {
    let (st_det, st_meta, st_med, has_location, search_str) = fetch_item_probes(app, item).await?;
    let statuses = (st_det, st_meta, st_med);
    if item.should_be_visible {
        assert_item_visible(
            item,
            statuses,
            has_location,
            &search_str,
            sitemap_paths,
            sitemap_xml,
            nav_labels,
        );
    } else {
        assert_item_hidden(
            item,
            statuses,
            &search_str,
            sitemap_paths,
            sitemap_xml,
            homepage_json,
            nav_labels,
        );
    }
    Ok(())
}

async fn assert_listing_visibility(app: &Router) -> TestResult {
    for post_type in ["BERITA", "ARTIKEL", "PENGUMUMAN"] {
        let (_, _, res) = send_json(
            app,
            Method::GET,
            &format!("/portal/public/posts?type={post_type}&limit=50"),
            None,
            None,
        )
        .await?;
        let text = res.to_string();
        assert!(text.contains(&format!("VIS_{post_type}_PUB")));
        for bad in ["DRAFT", "SCHED", "ARCH", "DEL"] {
            assert!(!text.contains(&format!("VIS_{post_type}_{bad}")));
        }
    }
    let (_, _, agenda_res) = send_json(
        app,
        Method::GET,
        "/portal/public/agenda?limit=50",
        None,
        None,
    )
    .await?;
    let agenda_text = agenda_res.to_string();
    assert!(agenda_text.contains("VIS_AGENDA_PUB"));
    for bad in ["DRAFT", "SCHED", "ARCH", "DEL"] {
        assert!(!agenda_text.contains(&format!("VIS_AGENDA_{bad}")));
    }
    let (_, _, album_res) = send_json(
        app,
        Method::GET,
        "/portal/public/albums?limit=50",
        None,
        None,
    )
    .await?;
    let album_text = album_res.to_string();
    assert!(album_text.contains("VIS_ALBUM_PUB"));
    for bad in ["DRAFT", "SCHED", "ARCH", "DEL"] {
        assert!(!album_text.contains(&format!("VIS_ALBUM_{bad}")));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn public_visibility_sweep_blocks_draft_scheduled_archived_and_deleted_everywhere(
    pool: PgPool,
) -> TestResult {
    let (app, state) = build_harness(pool.clone())?;
    let mut items = Vec::new();
    seed_post_states(&app, &pool, "BERITA", "BERITA", &mut items).await?;
    seed_post_states(&app, &pool, "ARTIKEL", "ARTIKEL", &mut items).await?;
    seed_post_states(&app, &pool, "PENGUMUMAN", "PENGUMUMAN", &mut items).await?;
    seed_agenda_states(&app, &pool, &mut items).await?;
    seed_album_states(&app, &pool, &mut items).await?;
    seed_page_states(&app, &pool, &mut items).await?;
    state.public_cache.invalidate().await;

    let (st_sm, _, sm) = send_json(&app, Method::GET, "/portal/public/sitemap", None, None).await?;
    assert_eq!(st_sm, StatusCode::OK);
    let sm_paths: Vec<&str> = sm["data"]
        .as_array()
        .ok_or("sitemap array")?
        .iter()
        .filter_map(|e| e["path"].as_str())
        .collect();
    let (st_xml, _, raw_xml) = send_raw(&app, Method::GET, "/sitemap.xml", None, None).await?;
    assert_eq!(st_xml, StatusCode::OK);
    let sitemap_xml = String::from_utf8(raw_xml)?;
    let (st_hp, _, hp) =
        send_json(&app, Method::GET, "/portal/public/homepage", None, None).await?;
    assert_eq!(st_hp, StatusCode::OK);
    let hp_str = hp.to_string();
    let (st_nav, _, nav) =
        send_json(&app, Method::GET, "/portal/public/navigation", None, None).await?;
    assert_eq!(st_nav, StatusCode::OK);
    let nav_labels: Vec<&str> = nav["data"]
        .as_array()
        .ok_or("nav array")?
        .iter()
        .filter_map(|e| e["label"].as_str())
        .collect();

    assert_listing_visibility(&app).await?;
    for item in &items {
        assert_visibility_item(&app, item, &sm_paths, &sitemap_xml, &hp_str, &nav_labels).await?;
    }
    Ok(())
}
