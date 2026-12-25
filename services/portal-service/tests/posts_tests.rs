use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, LOCATION};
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
use tokio::sync::Mutex;
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;

use platform_core::profiles::{NameProfile, ProfileLookup};
use portal_service::app::build_router;
use portal_service::clients::school_snapshot::{HttpSchoolSnapshot, SchoolSnapshotPort};
use portal_service::config::PortalConfig;
use portal_service::modules::merge_openapi;
use portal_service::modules::posts::{
    find_latest_public, find_public_meta, find_visible_for_sitemap, normalize_due_scheduled,
    search_public,
};
use portal_service::shared::public_cache::PublicCache;
use portal_service::shared::visibility::PostType;
use portal_service::state::{PortalState, S3PresignConfig};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct FakeIdentity {
    tokens: HashMap<String, Identity>,
}

impl FakeIdentity {
    fn new(user_id: Uuid) -> Self {
        let mut tokens = HashMap::new();
        tokens.insert(
            "tok-posts".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "editor-portal".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: vec![
                    "portal-posts.read".to_owned(),
                    "portal-posts.create".to_owned(),
                    "portal-posts.update".to_owned(),
                    "portal-posts.publish".to_owned(),
                    "portal-posts.delete".to_owned(),
                    "portal-categories.read".to_owned(),
                    "portal-categories.update".to_owned(),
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
                permissions: vec!["portal-posts.read".to_owned()],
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
struct RecordingAudit {
    entries: Mutex<Vec<AuditLogEntry>>,
    fail_with_503: AtomicBool,
}

#[async_trait]
impl AuditLogClient for RecordingAudit {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        if self.fail_with_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let mut guard = self.entries.lock().await;
        guard.push(entry);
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

struct TestHarness {
    app: Router,
    state: PortalState,
    audit: Arc<RecordingAudit>,
    profiles: Arc<FakeProfileLookup>,
    author_id: Uuid,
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

fn build_harness(pool: PgPool) -> Result<TestHarness, Box<dyn std::error::Error>> {
    let author_id = Uuid::new_v4();
    let cfg = test_portal_config()?;
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        "prov-tok".repeat(4),
        Duration::from_secs(3),
    );
    let profiles = Arc::new(FakeProfileLookup::new(author_id, "Ustadz Ahmad"));
    let profile_lookup: Arc<dyn ProfileLookup<NameProfile>> = profiles.clone();
    let school_snapshot: Arc<dyn SchoolSnapshotPort> = Arc::new(HttpSchoolSnapshot::new(
        client,
        cfg.platform.identity_service_url.clone(),
        None,
        None,
        None,
        Arc::clone(&profile_lookup),
        cfg.school_snapshot_cache_ttl,
    ));
    let audit = Arc::new(RecordingAudit::default());
    let state = PortalState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(FakeIdentity::new(author_id)),
        audit_log: audit.clone(),
        storage: Arc::new(NoopStorage),
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup,
        school_snapshot,
        public_cache: PublicCache::new(cfg.portal_public_cache_ttl, 512),
        portal_base_url: cfg.portal_base_url,
        portal_dist_path: cfg.portal_dist_path,
        cache_html: cfg.portal_cache_html,
    };
    let app = build_router(state.clone());
    Ok(TestHarness {
        app,
        state,
        audit,
        profiles,
        author_id,
    })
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

async fn category_id_by_slug(pool: &PgPool, slug: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM portal_post_categories WHERE slug = $1")
        .bind(slug)
        .fetch_one(pool)
        .await
}

#[sqlx::test(migrations = "./migrations")]
async fn post_create_sanitizes_html_enforces_type_specific_fields_allocates_unique_slug_and_syncs_tags_media(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;
    let cat_id = category_id_by_slug(&pool, "kegiatan").await?;
    let cover_id = insert_test_file(&pool, "cover").await?;
    let body_file_id = insert_test_file(&pool, "body").await?;
    let att_id = insert_test_file(&pool, "att").await?;
    let deleted_file_id = insert_test_file(&pool, "deleted").await?;
    sqlx::query("UPDATE files SET deleted_at = now() WHERE id = $1")
        .bind(deleted_file_id)
        .execute(&pool)
        .await?;

    let (st401, _, _) = send_json(&h.app, Method::GET, "/portal/posts", None, None).await?;
    assert_eq!(st401, StatusCode::UNAUTHORIZED);
    let (st403, _, _) =
        send_json(&h.app, Method::GET, "/portal/posts", Some("tok-none"), None).await?;
    assert_eq!(st403, StatusCode::FORBIDDEN);
    let (st_ro_403, _, _) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-read-only"),
        Some(json!({ "type": "BERITA", "title": "T", "summary": "S", "body": "<p>B</p>" })),
    )
    .await?;
    assert_eq!(st_ro_403, StatusCode::FORBIDDEN);

    for bad_type in ["BERITA", "ARTIKEL"] {
        let (st_exp, _, _) = send_json(
            &h.app,
            Method::POST,
            "/portal/posts",
            Some("tok-posts"),
            Some(json!({
                "type": bad_type,
                "title": "Ditolak Expires",
                "summary": "Ringkasan",
                "body": "<p>Isi</p>",
                "expiresAt": (Timestamp::now() + SignedDuration::from_hours(24)).to_string()
            })),
        )
        .await?;
        assert_eq!(st_exp, StatusCode::BAD_REQUEST);

        let (st_att, _, _) = send_json(
            &h.app,
            Method::POST,
            "/portal/posts",
            Some("tok-posts"),
            Some(json!({
                "type": bad_type,
                "title": "Ditolak Attachment",
                "summary": "Ringkasan",
                "body": "<p>Isi</p>",
                "attachmentFileId": att_id
            })),
        )
        .await?;
        assert_eq!(st_att, StatusCode::BAD_REQUEST);
    }

    let (st_del_cov, _, _) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "BERITA",
            "title": "Cover Deleted",
            "summary": "Ringkasan",
            "body": "<p>Isi</p>",
            "coverFileId": deleted_file_id
        })),
    )
    .await?;
    assert_eq!(st_del_cov, StatusCode::BAD_REQUEST);

    let (st_miss_cov, _, _) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "BERITA",
            "title": "Cover Missing",
            "summary": "Ringkasan",
            "body": "<p>Isi</p>",
            "coverFileId": Uuid::new_v4()
        })),
    )
    .await?;
    assert_eq!(st_miss_cov, StatusCode::BAD_REQUEST);

    let dangling_uuid = Uuid::new_v4();
    let dirty_html = format!(
        "<p>Pembuka</p><script>alert(1)</script><img src=\"/portal/public/media/{body_file_id}\" alt=\"Foto\"><img src=\"/portal/public/media/{dangling_uuid}\" alt=\"Ghost\">"
    );
    let (st_c1, _, c1) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "BERITA",
            "title": "Lomba Tahfidz Nasional",
            "summary": "Siswa meraih juara",
            "body": dirty_html,
            "coverFileId": cover_id,
            "coverAltText": "Siswa di panggung",
            "categoryId": cat_id,
            "tags": ["Tahfidz", "Prestasi Siswa"]
        })),
    )
    .await?;
    assert_eq!(st_c1, StatusCode::CREATED);
    assert_eq!(c1["data"]["slug"], "lomba-tahfidz-nasional");
    assert_eq!(c1["data"]["status"], "DRAFT");
    assert_eq!(c1["data"]["authorName"], "Ustadz Ahmad");
    let body_out = c1["data"]["body"].as_str().ok_or("missing body")?;
    assert!(!body_out.contains("<script"));
    assert!(body_out.contains(&format!("/portal/public/media/{body_file_id}")));
    let post1_id = Uuid::parse_str(c1["data"]["id"].as_str().ok_or("missing id")?)?;

    let tags_arr = c1["data"]["tags"].as_array().ok_or("missing tags")?;
    assert_eq!(tags_arr.len(), 2);

    let usage_rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT file_id, kind FROM portal_media_usages WHERE post_id = $1 ORDER BY kind ASC",
    )
    .bind(post1_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        usage_rows,
        vec![
            (body_file_id, "BODY".to_owned()),
            (cover_id, "COVER".to_owned()),
        ]
    );

    let (st_c2, _, c2) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "BERITA",
            "title": "Lomba Tahfidz Nasional",
            "summary": "Duplikat judul",
            "body": "<p>Kedua</p>"
        })),
    )
    .await?;
    assert_eq!(st_c2, StatusCode::CREATED);
    assert_eq!(c2["data"]["slug"], "lomba-tahfidz-nasional-2");

    let (st_ann, _, ann) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "PENGUMUMAN",
            "title": "Jadwal Libur",
            "summary": "Pengumuman resmi",
            "body": "<p>Libur</p>",
            "attachmentFileId": att_id,
            "expiresAt": (Timestamp::now() + SignedDuration::from_hours(24 * (7))).to_string()
        })),
    )
    .await?;
    assert_eq!(st_ann, StatusCode::CREATED);
    assert_eq!(ann["data"]["attachmentFileId"], att_id.to_string());
    assert!(ann["data"]["expiresAt"].is_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_update_optimistic_lock_and_slug_history_a_to_b_to_a_and_visibility_guard(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;
    let cat_id = category_id_by_slug(&pool, "akademik").await?;
    let cover_id = insert_test_file(&pool, "cover").await?;

    let (st_c, _, created) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "BERITA",
            "title": "Judul Awal",
            "summary": "Ringkasan awal",
            "body": "<p>Isi awal</p>",
            "coverFileId": cover_id,
            "coverAltText": "Alt cover",
            "categoryId": cat_id,
            "metaTitle": "Meta Kustom",
            "metaDescription": "Desk Kustom"
        })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let id = created["data"]["id"]
        .as_str()
        .ok_or("missing id")?
        .to_owned();

    let (st_title_only, _, upd1) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        Some(json!({
            "version": 0,
            "type": "ARTIKEL",
            "title": "Judul Diganti Tanpa Slug",
            "metaTitle": "   ",
            "metaDescription": null
        })),
    )
    .await?;
    assert_eq!(st_title_only, StatusCode::OK);
    assert_eq!(upd1["data"]["type"], "BERITA");
    assert_eq!(upd1["data"]["slug"], "judul-awal");
    assert_eq!(upd1["data"]["version"], 1);
    assert!(upd1["data"]["metaTitle"].is_null());
    assert!(upd1["data"]["metaDescription"].is_null());

    let (st_stale, _, stale_body) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        Some(json!({ "version": 0, "title": "Stale" })),
    )
    .await?;
    assert_eq!(st_stale, StatusCode::CONFLICT);
    assert_eq!(stale_body["code"], "CONCURRENT_MODIFICATION");

    let (st_pub1, _, pub1) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": 1 })),
    )
    .await?;
    assert_eq!(st_pub1, StatusCode::OK);
    assert_eq!(pub1["data"]["status"], "PUBLISHED");

    let (st_ab, _, ab) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        Some(json!({ "version": 2, "slug": "slug-b" })),
    )
    .await?;
    assert_eq!(st_ab, StatusCode::OK);
    assert_eq!(ab["data"]["slug"], "slug-b");

    let (st_301, loc_301, _) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts/berita/judul-awal",
        None,
        None,
    )
    .await?;
    assert_eq!(st_301, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(
        loc_301.as_deref(),
        Some("/portal/public/posts/berita/slug-b")
    );

    let (st_unpub, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/unpublish"),
        Some("tok-posts"),
        Some(json!({ "version": 3 })),
    )
    .await?;
    assert_eq!(st_unpub, StatusCode::OK);

    let (st_404_unpub, _, _) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts/berita/judul-awal",
        None,
        None,
    )
    .await?;
    assert_eq!(st_404_unpub, StatusCode::NOT_FOUND);

    let (st_repub, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": 4 })),
    )
    .await?;
    assert_eq!(st_repub, StatusCode::OK);

    let (st_ba, _, ba) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        Some(json!({ "version": 5, "slug": "judul-awal" })),
    )
    .await?;
    assert_eq!(st_ba, StatusCode::OK);
    assert_eq!(ba["data"]["slug"], "judul-awal");

    let (st_200_a, _, detail_a) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts/BERITA/judul-awal",
        None,
        None,
    )
    .await?;
    assert_eq!(st_200_a, StatusCode::OK);
    assert_eq!(detail_a["data"]["slug"], "judul-awal");
    assert_eq!(detail_a["data"]["metaTitle"], "Judul Diganti Tanpa Slug");
    assert_eq!(detail_a["data"]["metaDescription"], "Ringkasan awal");

    let (st_bad_type, _, _) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts/video/judul-awal",
        None,
        None,
    )
    .await?;
    assert_eq!(st_bad_type, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_publish_validation_422_schedule_audit_unpublish_archive_pin_delete_and_30d_restore(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;
    let cat_id = category_id_by_slug(&pool, "prestasi").await?;
    let cover_id = insert_test_file(&pool, "cover").await?;

    let (st_c, _, created) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "ARTIKEL",
            "title": "Artikel Lengkap",
            "summary": "Ringkasan artikel",
            "body": "<p>Konten artikel</p>"
        })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let id = created["data"]["id"]
        .as_str()
        .ok_or("missing id")?
        .to_owned();

    let (st_prev, _, prev) = send_json(
        &h.app,
        Method::GET,
        &format!("/portal/posts/{id}/preview"),
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_prev, StatusCode::OK);
    assert!(prev["data"]["publishedAt"].is_string());
    assert_eq!(prev["data"]["metaTitle"], "Artikel Lengkap");

    let (st_422_a, _, body_422_a) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": 0 })),
    )
    .await?;
    assert_eq!(st_422_a, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_422_a["code"], "INCOMPLETE_CONTENT");
    let missing = &body_422_a["data"]["missingFields"];
    assert_eq!(missing, &json!(["categoryId", "coverFileId"]));

    let (st_add_cov, _, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        Some(json!({
            "version": 0,
            "categoryId": cat_id,
            "coverFileId": cover_id
        })),
    )
    .await?;
    assert_eq!(st_add_cov, StatusCode::OK);

    let (st_422_alt, _, body_422_alt) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": 1 })),
    )
    .await?;
    assert_eq!(st_422_alt, StatusCode::UNPROCESSABLE_ENTITY);
    let missing = &body_422_alt["data"]["missingFields"];
    assert_eq!(missing, &json!(["coverAltText"]));

    let (st_add_alt, _, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        Some(json!({ "version": 1, "coverAltText": "Alt valid" })),
    )
    .await?;
    assert_eq!(st_add_alt, StatusCode::OK);

    let (st_past_sched, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({
            "version": 2,
            "scheduledAt": (Timestamp::now() - SignedDuration::from_mins(5)).to_string()
        })),
    )
    .await?;
    assert_eq!(st_past_sched, StatusCode::BAD_REQUEST);

    h.audit.fail_with_503.store(true, Ordering::SeqCst);
    let (st_pub_outage, _, pub_ok) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": 2 })),
    )
    .await?;
    assert_eq!(st_pub_outage, StatusCode::OK);
    assert_eq!(pub_ok["data"]["status"], "PUBLISHED");
    let published_at_str = pub_ok["data"]["publishedAt"]
        .as_str()
        .ok_or("missing publishedAt")?
        .to_owned();

    h.audit.fail_with_503.store(false, Ordering::SeqCst);
    let (st_unpub, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/unpublish"),
        Some("tok-posts"),
        Some(json!({ "version": 3 })),
    )
    .await?;
    assert_eq!(st_unpub, StatusCode::OK);

    let (st_repub, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": 4 })),
    )
    .await?;
    assert_eq!(st_repub, StatusCode::OK);

    let (st_pin, _, pinned) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/pin"),
        Some("tok-posts"),
        Some(json!({ "version": 5, "pinned": true })),
    )
    .await?;
    assert_eq!(st_pin, StatusCode::OK);
    assert!(pinned["data"]["pinnedAt"].is_string());

    let (st_arch, _, archived) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/archive"),
        Some("tok-posts"),
        Some(json!({ "version": 6 })),
    )
    .await?;
    assert_eq!(st_arch, StatusCode::OK);
    assert_eq!(archived["data"]["status"], "ARCHIVED");
    assert!(archived["data"]["publishedAt"].is_string());

    let (st_rest_active, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/restore"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_rest_active, StatusCode::BAD_REQUEST);

    let (st_del, _, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_rest_ok, _, restored) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/restore"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_rest_ok, StatusCode::OK);
    assert_eq!(restored["data"]["status"], "ARCHIVED");
    assert!(restored["data"]["deletedAt"].is_null());
    assert_ne!(published_at_str, "");

    let (st_del2, _, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_del2, StatusCode::NO_CONTENT);

    sqlx::query("UPDATE portal_posts SET deleted_at = now() - INTERVAL '31 days' WHERE id = $1")
        .bind(Uuid::parse_str(&id)?)
        .execute(&pool)
        .await?;

    let (st_rest_old, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/restore"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_rest_old, StatusCode::BAD_REQUEST);

    let logged = h.audit.entries.lock().await;
    let mut actions: Vec<&str> = logged.iter().map(|e| e.action.as_str()).collect();
    actions.retain(|action| action.starts_with("portal-posts."));
    assert_eq!(
        actions,
        vec![
            "portal-posts.unpublish",
            "portal-posts.publish",
            "portal-posts.delete",
            "portal-posts.delete",
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn public_posts_listing_announcements_scopes_related_and_author_fallback(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;
    let cat_keg = category_id_by_slug(&pool, "kegiatan").await?;
    let cat_aka = category_id_by_slug(&pool, "akademik").await?;
    let now = Timestamp::now();

    let id_pin = Uuid::parse_str("00000000-0000-0000-0000-000000000003")?;
    let id_tie_a = Uuid::parse_str("00000000-0000-0000-0000-000000000001")?;
    let id_tie_b = Uuid::parse_str("00000000-0000-0000-0000-000000000002")?;
    let id_same_cat = Uuid::parse_str("00000000-0000-0000-0000-000000000004")?;
    let id_other_cat = Uuid::parse_str("00000000-0000-0000-0000-000000000005")?;
    let same_ts = now - SignedDuration::from_mins(30);

    for (id, slug, cat, pub_at, pin_at) in [
        (
            id_pin,
            "berita-pin",
            cat_keg,
            now - SignedDuration::from_hours(5),
            Some(now),
        ),
        (id_tie_b, "berita-tie-b", cat_keg, same_ts, None),
        (id_tie_a, "berita-tie-a", cat_keg, same_ts, None),
        (
            id_same_cat,
            "berita-same",
            cat_keg,
            now - SignedDuration::from_mins(10),
            None,
        ),
        (
            id_other_cat,
            "berita-other",
            cat_aka,
            now - SignedDuration::from_mins(5),
            None,
        ),
    ] {
        sqlx::query(
            "INSERT INTO portal_posts (id, type, title, slug, summary, body, category_id, status, published_at, pinned_at, author_id)
             VALUES ($1, 'BERITA', $2, $2, 'Ringkasan', '<p>Isi</p>', $3, 'PUBLISHED', $4, $5, $6)",
        )
        .bind(id)
        .bind(slug)
        .bind(cat)
        .bind(jiff_sqlx::Timestamp::from(pub_at))
        .bind((pin_at).map(jiff_sqlx::Timestamp::from))
        .bind(h.author_id)
        .execute(&pool)
        .await?;
    }

    sqlx::query(
        "INSERT INTO portal_posts (type, title, slug, summary, body, category_id, status, published_at, expires_at, author_id)
         VALUES
           ('PENGUMUMAN', 'Aktif Pengumuman', 'aktif-pengumuman', 'S', '<p>B</p>', $1, 'PUBLISHED', $2, $3, $4),
           ('PENGUMUMAN', 'Arsip Pengumuman', 'arsip-pengumuman', 'S', '<p>B</p>', $1, 'PUBLISHED', $2, $5, $4)",
    )
    .bind(cat_keg)
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(24 * (2))))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(24 * (2))))
    .bind(h.author_id)
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(1)))
    .execute(&pool)
    .await?;

    let (st_list, _, list_body) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts?type=BERITA",
        None,
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert!(list_body["meta"].get("totalPages").is_none());
    let slugs: Vec<&str> = list_body["data"]
        .as_array()
        .ok_or("missing data")?
        .iter()
        .filter_map(|v| v["slug"].as_str())
        .collect();
    assert_eq!(
        slugs,
        vec![
            "berita-pin",
            "berita-other",
            "berita-same",
            "berita-tie-a",
            "berita-tie-b",
        ]
    );
    assert_eq!(list_body["data"][0]["isPinned"], true);

    let (st_act, _, act_body) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts?type=PENGUMUMAN&scope=active",
        None,
        None,
    )
    .await?;
    assert_eq!(st_act, StatusCode::OK);
    assert_eq!(act_body["data"].as_array().ok_or("missing")?.len(), 1);
    assert_eq!(act_body["data"][0]["slug"], "aktif-pengumuman");

    let (st_arc, _, arc_body) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts?type=PENGUMUMAN&scope=archive",
        None,
        None,
    )
    .await?;
    assert_eq!(st_arc, StatusCode::OK);
    assert_eq!(arc_body["data"].as_array().ok_or("missing")?.len(), 1);
    assert_eq!(arc_body["data"][0]["slug"], "arsip-pengumuman");

    let (st_rel, _, rel_body) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts/berita/berita-same/related",
        None,
        None,
    )
    .await?;
    assert_eq!(st_rel, StatusCode::OK);
    let rel_slugs: Vec<&str> = rel_body["data"]
        .as_array()
        .ok_or("missing rel")?
        .iter()
        .filter_map(|v| v["slug"].as_str())
        .collect();
    assert_eq!(
        rel_slugs,
        vec!["berita-tie-a", "berita-tie-b", "berita-pin", "berita-other"]
    );

    h.state.public_cache.invalidate().await;
    h.profiles.fail_outage.store(true, Ordering::SeqCst);

    let (st_deg, _, deg_body) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/posts/berita/berita-same",
        None,
        None,
    )
    .await?;
    assert_eq!(st_deg, StatusCode::OK);
    assert_eq!(deg_body["data"]["authorName"], "—");

    let latest_ann = find_latest_public(&h.state, PostType::Announcement, 5, now).await?;
    assert_eq!(latest_ann.len(), 1);
    assert_eq!(latest_ann[0].slug, "aktif-pengumuman");

    let searched = search_public(&h.state, "Aktif", 5, now).await?;
    assert_eq!(searched.len(), 1);

    let sitemap = find_visible_for_sitemap(&pool, now).await?;
    assert_eq!(sitemap.len(), 7);

    let meta = find_public_meta(&pool, PostType::News, "berita-same", now).await?;
    assert!(meta.is_some());
    Ok(())
}

async fn create_concurrent_pair(
    app: &Router,
    cat_id: Uuid,
    cover_id: Uuid,
) -> Result<(Value, Value), Box<dyn std::error::Error>> {
    let payload = |with_tags: bool| {
        let mut obj = json!({
            "type": "BERITA",
            "title": "Berita Serentak 100%",
            "summary": "Ringkasan",
            "body": "<p>Isi</p>",
            "coverFileId": cover_id,
            "coverAltText": "Alt",
            "categoryId": cat_id
        });
        if with_tags {
            obj["tags"] = json!(["Kilas"]);
        }
        obj
    };
    let req_a = send_json(
        app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(payload(true)),
    );
    let req_b = send_json(
        app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(payload(false)),
    );
    let (r1, r2) = tokio::join!(req_a, req_b);
    let (s1, _, b1) = r1?;
    let (s2, _, b2) = r2?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(s2, StatusCode::CREATED);
    Ok((b1, b2))
}

async fn assert_admin_filters_and_soft_delete(
    app: &Router,
    id2: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let (st_adm, _, adm) = send_json(
        app,
        Method::GET,
        "/portal/posts?type=BERITA&status=SCHEDULED&search=%25",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_adm, StatusCode::OK);
    assert_eq!(adm["meta"]["total"], 1);

    let (st_del, _, _) = send_json(
        app,
        Method::DELETE,
        &format!("/portal/posts/{id2}"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_excl, _, excl) = send_json(
        app,
        Method::GET,
        "/portal/posts?includeDeleted=false",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_excl, StatusCode::OK);
    assert_eq!(excl["meta"]["total"], 1);

    let (st_incl, _, incl) = send_json(
        app,
        Method::GET,
        "/portal/posts?includeDeleted=true",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_incl, StatusCode::OK);
    assert_eq!(incl["meta"]["total"], 2);
    Ok(())
}

async fn assert_pin_toggle(app: &Router, id1: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (st_pub, _, _) = send_json(
        app,
        Method::POST,
        &format!("/portal/posts/{id1}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": 1 })),
    )
    .await?;
    assert_eq!(st_pub, StatusCode::OK);

    let (st_pin1, _, p1) = send_json(
        app,
        Method::POST,
        &format!("/portal/posts/{id1}/pin"),
        Some("tok-posts"),
        Some(json!({ "version": 2, "pinned": true })),
    )
    .await?;
    assert_eq!(st_pin1, StatusCode::OK);
    assert!(p1["data"]["pinnedAt"].is_string());

    let (st_pin2, _, p2) = send_json(
        app,
        Method::POST,
        &format!("/portal/posts/{id1}/pin"),
        Some("tok-posts"),
        Some(json!({ "version": 3, "pinned": false })),
    )
    .await?;
    assert_eq!(st_pin2, StatusCode::OK);
    assert!(p2["data"]["pinnedAt"].is_null());
    Ok(())
}

async fn assert_public_filters(
    app: &Router,
    pool: &PgPool,
    cat_id: Uuid,
) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query("UPDATE portal_post_categories SET is_active = FALSE WHERE id = $1")
        .bind(cat_id)
        .execute(pool)
        .await?;

    let (st_cat, _, cat_list) = send_json(
        app,
        Method::GET,
        "/portal/public/posts?type=BERITA&categorySlug=kegiatan",
        None,
        None,
    )
    .await?;
    assert_eq!(st_cat, StatusCode::OK);
    assert_eq!(cat_list["meta"]["total"], 0);

    let (st_tag, _, tag_list) = send_json(
        app,
        Method::GET,
        "/portal/public/posts?type=BERITA&tagSlug=kilas",
        None,
        None,
    )
    .await?;
    assert_eq!(st_tag, StatusCode::OK);
    assert_eq!(tag_list["meta"]["total"], 1);

    let (st_wild, _, wild_list) = send_json(
        app,
        Method::GET,
        "/portal/public/posts?type=BERITA&search=%25",
        None,
        None,
    )
    .await?;
    assert_eq!(st_wild, StatusCode::OK);
    assert_eq!(wild_list["meta"]["total"], 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_creates_slug_collision_admin_filters_and_scheduled_visibility(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;
    let cat_id = category_id_by_slug(&pool, "kegiatan").await?;
    let cover_id = insert_test_file(&pool, "cover").await?;

    let (b1, b2) = create_concurrent_pair(&h.app, cat_id, cover_id).await?;
    let mut slugs = vec![
        b1["data"]["slug"].as_str().ok_or("missing s1")?.to_owned(),
        b2["data"]["slug"].as_str().ok_or("missing s2")?.to_owned(),
    ];
    slugs.sort();
    assert_eq!(
        slugs,
        vec![
            "berita-serentak-100".to_owned(),
            "berita-serentak-100-2".to_owned(),
        ]
    );

    let id1 = b1["data"]["id"].as_str().ok_or("missing id1")?;
    let id2 = b2["data"]["id"].as_str().ok_or("missing id2")?;
    let slug1 = b1["data"]["slug"].as_str().ok_or("missing slug1")?;

    let (st_sched, _, sched_b) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id1}/publish"),
        Some("tok-posts"),
        Some(json!({
            "version": 0,
            "scheduledAt": (Timestamp::now() + SignedDuration::from_hours(2)).to_string()
        })),
    )
    .await?;
    assert_eq!(st_sched, StatusCode::OK);
    assert_eq!(sched_b["data"]["status"], "SCHEDULED");

    let (st_rel_404, _, _) = send_json(
        &h.app,
        Method::GET,
        &format!("/portal/public/posts/berita/{slug1}/related"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_rel_404, StatusCode::NOT_FOUND);

    let (st_dup, _, dup_body) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/posts/{id2}"),
        Some("tok-posts"),
        Some(json!({ "version": 0, "slug": slug1 })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    assert_eq!(dup_body["code"], "DUPLICATE_SLUG");

    assert_admin_filters_and_soft_delete(&h.app, id2).await?;
    assert_pin_toggle(&h.app, id1).await?;
    assert_public_filters(&h.app, &pool, cat_id).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn normalize_due_scheduled_relabels_due_posts_only(pool: PgPool) -> TestResult {
    let author_id = Uuid::new_v4();
    let now = Timestamp::now();
    sqlx::query(
        "INSERT INTO portal_posts (type, title, slug, summary, body, status, published_at, scheduled_at, author_id, deleted_at)
         VALUES
           ('BERITA', 'Due', 'due-post', 'S', '<p>B</p>', 'SCHEDULED', $1, $1, $2, NULL),
           ('BERITA', 'Future', 'future-post', 'S', '<p>B</p>', 'SCHEDULED', $3, $3, $2, NULL),
           ('BERITA', 'Deleted Due', 'deleted-due', 'S', '<p>B</p>', 'SCHEDULED', $1, $1, $2, $4)",
    )
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(2)))
    .bind(author_id)
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(1)))
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(&pool)
    .await?;

    let affected = normalize_due_scheduled(&pool, now).await?;
    assert_eq!(affected, 1);

    let statuses: Vec<(String, String)> =
        sqlx::query_as("SELECT slug, status FROM portal_posts ORDER BY slug ASC")
            .fetch_all(&pool)
            .await?;
    assert_eq!(
        statuses,
        vec![
            ("deleted-due".to_owned(), "SCHEDULED".to_owned()),
            ("due-post".to_owned(), "PUBLISHED".to_owned()),
            ("future-post".to_owned(), "SCHEDULED".to_owned()),
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn restored_post_with_soft_deleted_category_fails_publish_422(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone())?;
    let cat_id = category_id_by_slug(&pool, "kegiatan").await?;
    let cover_id = insert_test_file(&pool, "cov").await?;

    let (st_c, _, created) = send_json(
        &h.app,
        Method::POST,
        "/portal/posts",
        Some("tok-posts"),
        Some(json!({
            "type": "BERITA",
            "title": "Berita Kategori Terhapus",
            "summary": "Ringkasan",
            "body": "<p>Isi berita</p>",
            "categoryId": cat_id,
            "coverFileId": cover_id,
            "coverAltText": "Alt cover"
        })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().ok_or("missing id")?;

    let (st_del, _, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/portal/posts/{id}"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    sqlx::query("UPDATE portal_post_categories SET deleted_at = now() WHERE id = $1")
        .bind(cat_id)
        .execute(&pool)
        .await?;

    let (st_rest, _, restored) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/restore"),
        Some("tok-posts"),
        None,
    )
    .await?;
    assert_eq!(st_rest, StatusCode::OK);
    let version = restored["data"]["version"]
        .as_i64()
        .ok_or("missing version")?;

    let (st_pub, _, pub_body) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/posts/{id}/publish"),
        Some("tok-posts"),
        Some(json!({ "version": version })),
    )
    .await?;
    assert_eq!(st_pub, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(pub_body["code"], "INCOMPLETE_CONTENT");
    assert_eq!(pub_body["data"]["missingFields"], json!(["categoryId"]));
    Ok(())
}

#[test]
fn posts_openapi_contains_expected_paths_and_schemas() -> TestResult {
    #[derive(OpenApi)]
    #[openapi(info(title = "Portal Test"))]
    struct RootApi;

    let mut doc = RootApi::openapi();
    merge_openapi(&mut doc);
    let json = serde_json::to_value(&doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    for expected in [
        "/portal/posts",
        "/portal/posts/{id}",
        "/portal/posts/{id}/preview",
        "/portal/posts/{id}/publish",
        "/portal/posts/{id}/unpublish",
        "/portal/posts/{id}/archive",
        "/portal/posts/{id}/pin",
        "/portal/posts/{id}/restore",
        "/portal/public/posts",
        "/portal/public/posts/{type}/{slug}",
        "/portal/public/posts/{type}/{slug}/related",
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
        "PostSummaryDto",
        "PostDetailDto",
        "PostAdminSummaryDto",
        "PostAdminDetailDto",
        "CreatePostInput",
        "UpdatePostInput",
        "PublishPostInput",
        "PinPostInput",
        "VersionInput",
        "AnnouncementScope",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
