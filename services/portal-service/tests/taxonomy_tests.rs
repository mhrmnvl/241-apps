mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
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
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::{PortalState, S3PresignConfig};
use service_kit::profiles::{NameProfile, ProfileBatchClient, ProfileLookup};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct FakeIdentity {
    tokens: HashMap<String, Identity>,
}

impl FakeIdentity {
    fn new(user_id: Uuid) -> Self {
        let mut tokens = HashMap::new();
        tokens.insert(
            "tok-taxonomy".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "admin-portal".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: vec![
                    "portal-categories.read".to_owned(),
                    "portal-categories.create".to_owned(),
                    "portal-categories.update".to_owned(),
                    "portal-categories.delete".to_owned(),
                    "portal-tags.read".to_owned(),
                    "portal-tags.create".to_owned(),
                    "portal-tags.update".to_owned(),
                    "portal-tags.delete".to_owned(),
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
                    "portal-categories.read".to_owned(),
                    "portal-tags.read".to_owned(),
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
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        let mut guard = self
            .objects
            .lock()
            .map_err(|_| AppError::internal("storage lock poisoned"))?;
        guard.remove(key);
        Ok(())
    }
}

fn build_state(pool: PgPool, user_id: Uuid) -> Result<PortalState, Box<dyn std::error::Error>> {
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
    let cfg = PortalConfig::from_env_with(|k| env.get(k).cloned())?;
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        "prov-tok".repeat(4),
        Duration::from_secs(3),
    );
    let profile_lookup: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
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
        storage: Arc::new(InMemoryStorage::default()),
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup,
        employee_directory: common::no_employees(),
        admission_info: common::no_admission(),
        library_shelf: common::no_library(),
        school_snapshot,
        public_cache: PublicCache::new(cfg.portal_public_cache_ttl, 512),
        portal_base_url: cfg.portal_base_url,
    })
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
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
    let raw = to_bytes(resp.into_body(), 256 * 1024).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, json))
}

async fn assert_category_permission_guards(app: &Router) -> TestResult {
    let random_id = Uuid::new_v4();
    for (method, uri, body) in [
        (Method::GET, "/portal/categories".to_owned(), None),
        (
            Method::POST,
            "/portal/categories".to_owned(),
            Some(json!({ "name": "Baru" })),
        ),
        (
            Method::PATCH,
            format!("/portal/categories/{random_id}"),
            Some(json!({ "name": "Ubah" })),
        ),
        (
            Method::DELETE,
            format!("/portal/categories/{random_id}"),
            None,
        ),
    ] {
        let (s401, _) = send_json(app, method.clone(), &uri, None, body.clone()).await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED);
        let (s403, _) = send_json(app, method, &uri, Some("tok-none"), body).await?;
        assert_eq!(s403, StatusCode::FORBIDDEN);
    }
    let (r_ok, _) = send_json(
        app,
        Method::GET,
        "/portal/categories",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(r_ok, StatusCode::OK);
    let (w_403, _) = send_json(
        app,
        Method::POST,
        "/portal/categories",
        Some("tok-read-only"),
        Some(json!({ "name": "Ditolak" })),
    )
    .await?;
    assert_eq!(w_403, StatusCode::FORBIDDEN);
    Ok(())
}

async fn assert_category_create_validation_and_create(
    app: &Router,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    for invalid in [
        json!({ "name": "A" }),
        json!({ "name": "a".repeat(101) }),
        json!({ "name": "---" }),
        json!({ "name": "Valid", "slug": "---" }),
        json!({ "name": "Valid", "slug": "a".repeat(121) }),
        json!({ "name": "Valid", "displayOrder": -1 }),
    ] {
        let (st, _) = send_json(
            app,
            Method::POST,
            "/portal/categories",
            Some("tok-taxonomy"),
            Some(invalid),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    let (st_dup_seed, _) = send_json(
        app,
        Method::POST,
        "/portal/categories",
        Some("tok-taxonomy"),
        Some(json!({ "name": "Kegiatan" })),
    )
    .await?;
    assert_eq!(st_dup_seed, StatusCode::CONFLICT);
    let (st_c, created) = send_json(
        app,
        Method::POST,
        "/portal/categories",
        Some("tok-taxonomy"),
        Some(json!({
            "name": "  Berita Madrasah! ",
            "description": "   Info penting  ",
            "displayOrder": 5
        })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    assert_eq!(created["data"]["slug"], "berita-madrasah");
    assert_eq!(created["data"]["description"], "Info penting");
    assert_eq!(created["data"]["isActive"], true);
    assert_eq!(created["data"]["displayOrder"], 5);
    Ok(Uuid::parse_str(
        created["data"]["id"].as_str().ok_or("missing cat id")?,
    )?)
}

async fn assert_category_update(app: &Router, cat_id: Uuid) -> TestResult {
    let (st_p, patched) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/categories/{cat_id}"),
        Some("tok-taxonomy"),
        Some(json!({
            "name": "Berita Utama",
            "description": "",
            "isActive": false,
            "displayOrder": 7
        })),
    )
    .await?;
    assert_eq!(st_p, StatusCode::OK);
    assert_eq!(patched["data"]["name"], "Berita Utama");
    assert_eq!(patched["data"]["slug"], "berita-madrasah");
    assert!(patched["data"]["description"].is_null());
    assert_eq!(patched["data"]["isActive"], false);
    assert_eq!(patched["data"]["displayOrder"], 7);

    let (st_dup_upd, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/categories/{cat_id}"),
        Some("tok-taxonomy"),
        Some(json!({ "slug": "kegiatan" })),
    )
    .await?;
    assert_eq!(st_dup_upd, StatusCode::CONFLICT);

    let (st_404, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/categories/{}", Uuid::new_v4()),
        Some("tok-taxonomy"),
        Some(json!({ "name": "Tidak Ada" })),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}

async fn seed_posts_for_delete_guard(pool: &PgPool, cat_id: Uuid) -> TestResult {
    let author_id = Uuid::new_v4();
    let base_time = Timestamp::now() - SignedDuration::from_hours(10);
    for idx in 1..=6 {
        sqlx::query(
            "INSERT INTO portal_posts (type, title, slug, summary, body, category_id, author_id, updated_at)
             VALUES ('BERITA', $1, $2, 'S', '<p>B</p>', $3, $4, $5)",
        )
        .bind(format!("Judul {idx}"))
        .bind(format!("judul-{idx}"))
        .bind(cat_id)
        .bind(author_id)
        .bind(jiff_sqlx::Timestamp::from(base_time + SignedDuration::from_mins(idx)))
        .execute(pool)
        .await?;
    }
    sqlx::query(
        "INSERT INTO portal_posts (type, title, slug, summary, body, category_id, author_id, deleted_at)
         VALUES ('BERITA', 'Terhapus', 'terhapus', 'S', '<p>B</p>', $1, $2, now())",
    )
    .bind(cat_id)
    .bind(author_id)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn categories_crud_permissions_partial_unique_slug_and_delete_guard(
    pool: PgPool,
) -> TestResult {
    let state = build_state(pool.clone(), Uuid::new_v4())?;
    let app = build_router(state);

    assert_category_permission_guards(&app).await?;

    let (st_list, list_body) = send_json(
        &app,
        Method::GET,
        "/portal/categories",
        Some("tok-taxonomy"),
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    let seeded = list_body["data"].as_array().ok_or("missing seeded array")?;
    let seeded_slugs: Vec<&str> = seeded
        .iter()
        .filter_map(|item| item["slug"].as_str())
        .collect();
    assert_eq!(
        seeded_slugs,
        vec!["kegiatan", "prestasi", "akademik", "kesantrian"]
    );

    let cat_id = assert_category_create_validation_and_create(&app).await?;
    assert_category_update(&app, cat_id).await?;
    seed_posts_for_delete_guard(&pool, cat_id).await?;

    let (st_in_use, in_use_body) = send_json(
        &app,
        Method::DELETE,
        &format!("/portal/categories/{cat_id}"),
        Some("tok-taxonomy"),
        None,
    )
    .await?;
    assert_eq!(st_in_use, StatusCode::CONFLICT);
    assert_eq!(in_use_body["code"], "CATEGORY_IN_USE");
    assert_eq!(in_use_body["data"]["count"], 6);
    let titles: Vec<&str> = in_use_body["data"]["sampleTitles"]
        .as_array()
        .ok_or("missing sampleTitles")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(titles, ["Judul 6", "Judul 5", "Judul 4"]);

    sqlx::query("UPDATE portal_posts SET deleted_at = now() WHERE category_id = $1")
        .bind(cat_id)
        .execute(&pool)
        .await?;

    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/portal/categories/{cat_id}"),
        Some("tok-taxonomy"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_del_again, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/portal/categories/{cat_id}"),
        Some("tok-taxonomy"),
        None,
    )
    .await?;
    assert_eq!(st_del_again, StatusCode::NOT_FOUND);

    let (st_recreate, recreated) = send_json(
        &app,
        Method::POST,
        "/portal/categories",
        Some("tok-taxonomy"),
        Some(json!({ "name": "Berita Madrasah Baru", "slug": "berita-madrasah" })),
    )
    .await?;
    assert_eq!(st_recreate, StatusCode::CREATED);
    assert_eq!(recreated["data"]["slug"], "berita-madrasah");
    Ok(())
}

async fn insert_visibility_matrix_posts(pool: &PgPool, cat_id: Uuid) -> TestResult {
    let author_id = Uuid::new_v4();
    let now = Timestamp::now();
    let ten_mins_ago = Some(now - SignedDuration::from_mins(10));
    let one_min_ago = Some(now - SignedDuration::from_mins(1));
    let two_days_ago = Some(now - SignedDuration::from_hours(24 * (2)));
    let one_hour_ago = Some(now - SignedDuration::from_hours(1));
    let one_hour_ahead = Some(now + SignedDuration::from_hours(1));
    let rows = [
        ("BERITA", "p1", "PUBLISHED", ten_mins_ago, None, None),
        ("ARTIKEL", "p2", "SCHEDULED", one_min_ago, None, None),
        (
            "PENGUMUMAN",
            "p3",
            "PUBLISHED",
            two_days_ago,
            one_hour_ago,
            None,
        ),
        ("BERITA", "p4", "DRAFT", None, None, None),
        ("BERITA", "p5", "SCHEDULED", one_hour_ahead, None, None),
        ("BERITA", "p6", "ARCHIVED", one_hour_ago, None, None),
        ("BERITA", "p7", "PUBLISHED", one_hour_ago, None, Some(now)),
        ("BERITA", "p8", "PUBLISHED", None, None, None),
    ];
    for (post_type, slug, status, published_at, expires_at, deleted_at) in rows {
        sqlx::query(
            "INSERT INTO portal_posts
             (type, title, slug, summary, body, category_id, status, published_at, expires_at, author_id, deleted_at)
             VALUES ($1, $2, $2, 'S', '<p>B</p>', $3, $4, $5, $6, $7, $8)",
        )
        .bind(post_type)
        .bind(slug)
        .bind(cat_id)
        .bind(status)
        .bind((published_at).map(jiff_sqlx::Timestamp::from))
        .bind((expires_at).map(jiff_sqlx::Timestamp::from))
        .bind(author_id)
        .bind((deleted_at).map(jiff_sqlx::Timestamp::from))
        .execute(pool)
        .await?;
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn public_categories_counts_visible_posts_including_expired_announcements_and_caches(
    pool: PgPool,
) -> TestResult {
    let state = build_state(pool.clone(), Uuid::new_v4())?;
    let app = build_router(state);

    let (st_inactive, _) = send_json(
        &app,
        Method::POST,
        "/portal/categories",
        Some("tok-taxonomy"),
        Some(json!({ "name": "Nonaktif", "isActive": false, "displayOrder": 0 })),
    )
    .await?;
    assert_eq!(st_inactive, StatusCode::CREATED);

    let (st_to_del, del_body) = send_json(
        &app,
        Method::POST,
        "/portal/categories",
        Some("tok-taxonomy"),
        Some(json!({ "name": "Terhapus", "isActive": true, "displayOrder": 0 })),
    )
    .await?;
    assert_eq!(st_to_del, StatusCode::CREATED);
    let del_id = del_body["data"]["id"].as_str().ok_or("missing del id")?;
    let (st_d, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/portal/categories/{del_id}"),
        Some("tok-taxonomy"),
        None,
    )
    .await?;
    assert_eq!(st_d, StatusCode::NO_CONTENT);

    let activity_id: Uuid =
        sqlx::query_scalar("SELECT id FROM portal_post_categories WHERE slug = 'kegiatan'")
            .fetch_one(&pool)
            .await?;
    insert_visibility_matrix_posts(&pool, activity_id).await?;

    let (st_pub, pub_body) =
        send_json(&app, Method::GET, "/portal/public/categories", None, None).await?;
    assert_eq!(st_pub, StatusCode::OK);
    let items = pub_body["data"].as_array().ok_or("missing public cats")?;
    let slugs: Vec<&str> = items.iter().filter_map(|i| i["slug"].as_str()).collect();
    assert_eq!(
        slugs,
        vec!["kegiatan", "prestasi", "akademik", "kesantrian"]
    );
    assert_eq!(items[0]["publishedCount"], 3);
    assert_eq!(items[1]["publishedCount"], 0);

    sqlx::query("UPDATE portal_post_categories SET name = 'Kegiatan Diedit' WHERE id = $1")
        .bind(activity_id)
        .execute(&pool)
        .await?;
    let (_, cached_body) =
        send_json(&app, Method::GET, "/portal/public/categories", None, None).await?;
    assert_eq!(cached_body["data"][0]["name"], "Kegiatan");

    let achievement_id: Uuid =
        sqlx::query_scalar("SELECT id FROM portal_post_categories WHERE slug = 'prestasi'")
            .fetch_one(&pool)
            .await?;
    let (st_mut, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/portal/categories/{achievement_id}"),
        Some("tok-taxonomy"),
        Some(json!({ "displayOrder": 2 })),
    )
    .await?;
    assert_eq!(st_mut, StatusCode::OK);

    let (_, fresh_body) =
        send_json(&app, Method::GET, "/portal/public/categories", None, None).await?;
    assert_eq!(fresh_body["data"][0]["name"], "Kegiatan Diedit");
    Ok(())
}

async fn assert_tag_permission_guards(app: &Router) -> TestResult {
    let random_id = Uuid::new_v4();
    for (method, uri, body) in [
        (Method::GET, "/portal/tags".to_owned(), None),
        (
            Method::POST,
            "/portal/tags".to_owned(),
            Some(json!({ "name": "Baru" })),
        ),
        (
            Method::PATCH,
            format!("/portal/tags/{random_id}"),
            Some(json!({ "name": "Ubah" })),
        ),
        (Method::DELETE, format!("/portal/tags/{random_id}"), None),
    ] {
        let (s401, _) = send_json(app, method.clone(), &uri, None, body.clone()).await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED);
        let (s403, _) = send_json(app, method, &uri, Some("tok-none"), body).await?;
        assert_eq!(s403, StatusCode::FORBIDDEN);
    }
    Ok(())
}

async fn assert_tag_create(app: &Router) -> Result<Uuid, Box<dyn std::error::Error>> {
    for bad in [
        json!({ "name": "x" }),
        json!({ "name": "a".repeat(61) }),
        json!({ "name": "!!!" }),
    ] {
        let (st, _) = send_json(
            app,
            Method::POST,
            "/portal/tags",
            Some("tok-taxonomy"),
            Some(bad),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (s1, b1) = send_json(
        app,
        Method::POST,
        "/portal/tags",
        Some("tok-taxonomy"),
        Some(json!({ "name": "  Pramuka Inti " })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(b1["data"]["name"], "Pramuka Inti");
    assert_eq!(b1["data"]["slug"], "pramuka-inti");
    let tag1_id = Uuid::parse_str(b1["data"]["id"].as_str().ok_or("missing tag1 id")?)?;

    let (s2, _) = send_json(
        app,
        Method::POST,
        "/portal/tags",
        Some("tok-taxonomy"),
        Some(json!({ "name": "Olimpiade Sains" })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);

    let (s_dup, _) = send_json(
        app,
        Method::POST,
        "/portal/tags",
        Some("tok-taxonomy"),
        Some(json!({ "name": "PRAMUKA INTI" })),
    )
    .await?;
    assert_eq!(s_dup, StatusCode::CONFLICT);
    Ok(tag1_id)
}

async fn assert_tag_search(app: &Router) -> TestResult {
    let (s_search, b_search) = send_json(
        app,
        Method::GET,
        "/portal/tags?search=pram",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(s_search, StatusCode::OK);
    let matched = b_search["data"].as_array().ok_or("missing search array")?;
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0]["slug"], "pramuka-inti");

    let (s_wild, b_wild) = send_json(
        app,
        Method::GET,
        "/portal/tags?search=%25",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(s_wild, StatusCode::OK);
    assert_eq!(
        b_wild["data"].as_array().ok_or("missing wild array")?.len(),
        0
    );
    Ok(())
}

async fn assert_tag_rename(app: &Router, tag1_id: Uuid) -> TestResult {
    let (s_ren, b_ren) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/tags/{tag1_id}"),
        Some("tok-taxonomy"),
        Some(json!({ "name": "Kepramukaan" })),
    )
    .await?;
    assert_eq!(s_ren, StatusCode::OK);
    assert_eq!(b_ren["data"]["name"], "Kepramukaan");
    assert_eq!(b_ren["data"]["slug"], "pramuka-inti");

    let (s_ren_bad, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/tags/{tag1_id}"),
        Some("tok-taxonomy"),
        Some(json!({ "name": "a" })),
    )
    .await?;
    assert_eq!(s_ren_bad, StatusCode::BAD_REQUEST);

    let (s_ren_404, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/tags/{}", Uuid::new_v4()),
        Some("tok-taxonomy"),
        Some(json!({ "name": "Tag Baru" })),
    )
    .await?;
    assert_eq!(s_ren_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn tags_crud_search_rename_keeps_slug_and_hard_delete_cascades(pool: PgPool) -> TestResult {
    let state = build_state(pool.clone(), Uuid::new_v4())?;
    let app = build_router(state);

    assert_tag_permission_guards(&app).await?;
    let tag1_id = assert_tag_create(&app).await?;
    assert_tag_search(&app).await?;
    assert_tag_rename(&app, tag1_id).await?;

    let (s_pub, b_pub) = send_json(&app, Method::GET, "/portal/public/tags", None, None).await?;
    assert_eq!(s_pub, StatusCode::OK);
    let pub_names: Vec<&str> = b_pub["data"]
        .as_array()
        .ok_or("missing public tags")?
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(pub_names, vec!["Kepramukaan", "Olimpiade Sains"]);

    let post_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_posts (type, title, slug, summary, body, author_id)
         VALUES ('BERITA', 'Berita Tag', 'berita-tag', 'S', '<p>B</p>', $1)
         RETURNING id",
    )
    .bind(Uuid::new_v4())
    .fetch_one(&pool)
    .await?;
    sqlx::query("INSERT INTO portal_post_tags (post_id, tag_id) VALUES ($1, $2)")
        .bind(post_id)
        .bind(tag1_id)
        .execute(&pool)
        .await?;

    let (s_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/portal/tags/{tag1_id}"),
        Some("tok-taxonomy"),
        None,
    )
    .await?;
    assert_eq!(s_del, StatusCode::NO_CONTENT);

    let join_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM portal_post_tags WHERE tag_id = $1")
            .bind(tag1_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(join_count, 0);

    let post_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM portal_posts WHERE id = $1)")
            .bind(post_id)
            .fetch_one(&pool)
            .await?;
    assert!(post_exists);

    let (s_pub_after, b_pub_after) =
        send_json(&app, Method::GET, "/portal/public/tags", None, None).await?;
    assert_eq!(s_pub_after, StatusCode::OK);
    let after_names: Vec<&str> = b_pub_after["data"]
        .as_array()
        .ok_or("missing after tags")?
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(after_names, vec!["Olimpiade Sains"]);

    let (s_del_404, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/portal/tags/{tag1_id}"),
        Some("tok-taxonomy"),
        None,
    )
    .await?;
    assert_eq!(s_del_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[test]
fn taxonomy_openapi_contains_expected_paths_and_schemas() -> TestResult {
    #[derive(OpenApi)]
    #[openapi(info(title = "Portal Test"))]
    struct RootApi;

    let mut doc = RootApi::openapi();
    portal_service::modules::merge_openapi(&mut doc);
    let json = serde_json::to_value(&doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    for expected in [
        "/portal/categories",
        "/portal/categories/{id}",
        "/portal/public/categories",
        "/portal/tags",
        "/portal/tags/{id}",
        "/portal/public/tags",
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
        "PostCategoryDto",
        "PublicPostCategoryDto",
        "PostCategoryRefDto",
        "CreateCategoryInput",
        "UpdateCategoryInput",
        "PostTagDto",
        "PostTagRefDto",
        "CreateTagInput",
        "UpdateTagInput",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
