use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{
    AUTHORIZATION, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, LOCATION, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Method, Request, StatusCode};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;

use portal_service::app::build_router;
use portal_service::config::PortalConfig;
use portal_service::modules::merge_openapi;
use portal_service::modules::pages::{
    PageMetaRecord, PublicSearchPageItemDto, find_public_meta as find_page_meta,
    find_visible_for_sitemap as find_page_sitemap, search_public as search_public_pages,
};
use portal_service::modules::school_profile::extract_editorial_file_ids;
use portal_service::platform::profile_lookup::{ProfileLookupPort, ProfileSummary};
use portal_service::platform::school_snapshot::{
    SchoolEmployeeSnapshot, SchoolIdentitySnapshot, SchoolLeadershipMemberDto, SchoolSnapshot,
    SchoolSnapshotPort, SchoolStudentSnapshot,
};
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::{PortalState, S3PresignConfig};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SAMPLE_JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46];
const SAMPLE_PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
const SAMPLE_GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";
const SAMPLE_WEBP: &[u8] = b"RIFF\x1a\x00\x00\x00WEBPVP8 \x0e\x00\x00\x00\x30\x01\x00\x9d\x01\x2a\x01\x00\x01\x00\x02\x00\x34\x25\xa4\x00\x03\x70\x00\xfe\xfb\xfd\x50\x00";
const SAMPLE_PDF: &[u8] = b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n%%EOF\n";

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
                    "portal-pages.read".to_owned(),
                    "portal-pages.create".to_owned(),
                    "portal-pages.update".to_owned(),
                    "portal-pages.publish".to_owned(),
                    "portal-pages.delete".to_owned(),
                    "portal-settings.read".to_owned(),
                    "portal-settings.update".to_owned(),
                    "files.delete".to_owned(),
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
                    "portal-pages.read".to_owned(),
                    "portal-settings.read".to_owned(),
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

struct NoopProfileLookup;

#[async_trait]
impl ProfileLookupPort for NoopProfileLookup {
    async fn find_by_user_ids(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        Ok(HashMap::new())
    }
}

struct FakeSchoolSnapshot {
    leader_id: Uuid,
}

#[async_trait]
impl SchoolSnapshotPort for FakeSchoolSnapshot {
    async fn get_snapshot(&self) -> SchoolSnapshot {
        SchoolSnapshot {
            identity: Some(SchoolIdentitySnapshot {
                name: "MTs Persis 241 Al-Ikhlash".to_owned(),
                email: Some("info@mts241alikhlash.sch.id".to_owned()),
                phone: None,
                nsm: Some("121232040241".to_owned()),
                npsn: Some("20278241".to_owned()),
                address: None,
                surname: Some("Al-Ikhlash".to_owned()),
                status: None,
                type_name: None,
                website: None,
                latitude: None,
                longitude: None,
                address_parts: None,
                social_medias: Vec::new(),
            }),
            academic: None,
            employee: Some(SchoolEmployeeSnapshot {
                total_employees: 30,
                teacher_count: 24,
                staff_count: 6,
                leadership: vec![SchoolLeadershipMemberDto {
                    user_id: self.leader_id,
                    name: Some("Ustadz Ahmad".to_owned()),
                    position_name: "Mudir".to_owned(),
                }],
            }),
            student: Some(SchoolStudentSnapshot {
                active_student_count: 320,
                graduated_student_count: 150,
            }),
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
    ]);
    Ok(PortalConfig::from_env_with(|k| env.get(k).cloned())?)
}

struct TestHarness {
    app: Router,
    leader_id: Uuid,
}

fn build_harness(pool: PgPool) -> Result<TestHarness, Box<dyn std::error::Error>> {
    let user_id = Uuid::new_v4();
    let leader_id = Uuid::new_v4();
    let cfg = test_portal_config()?;
    let storage: Arc<dyn ObjectStoragePort> = Arc::new(InMemoryStorage::default());
    let profile_lookup: Arc<dyn ProfileLookupPort> = Arc::new(NoopProfileLookup);
    let school_snapshot: Arc<dyn SchoolSnapshotPort> = Arc::new(FakeSchoolSnapshot { leader_id });
    let state = PortalState {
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
    };
    Ok(TestHarness {
        app: build_router(state),
        leader_id,
    })
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, HashMap<String, String>, Value), Box<dyn std::error::Error>> {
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
    let raw = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, headers, json))
}

async fn send_upload(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "PORTALTESTBOUNDARY";
    let mut body = Vec::new();
    let header = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
    );
    body.extend_from_slice(header.as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(
            CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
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

async fn insert_test_file(pool: &PgPool, mime: &str, ext: &str) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $2, $3, $4, 1234, $5)",
    )
    .bind(id)
    .bind(format!("{id}.{ext}"))
    .bind(format!("upload.{ext}"))
    .bind(mime)
    .bind(format!("portal/files/Umum/{id}.{ext}"))
    .execute(pool)
    .await?;
    Ok(id)
}

async fn assert_media_reachable(app: &Router, file_id: Uuid, expected: bool) -> TestResult {
    let (status, headers, _) = send_json(
        app,
        Method::GET,
        &format!("/portal/public/media/{file_id}"),
        None,
        None,
    )
    .await?;
    if expected {
        assert_eq!(status, StatusCode::FOUND);
        assert!(headers.contains_key(LOCATION.as_str()));
    } else {
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    Ok(())
}

async fn assert_page_auth_guards(app: &Router) -> TestResult {
    let (s401, _, _) = send_json(app, Method::GET, "/portal/pages", None, None).await?;
    assert_eq!(s401, StatusCode::UNAUTHORIZED);
    let (s403, _, _) = send_json(app, Method::GET, "/portal/pages", Some("tok-none"), None).await?;
    assert_eq!(s403, StatusCode::FORBIDDEN);
    let (s_ro, _, _) = send_json(
        app,
        Method::POST,
        "/portal/pages",
        Some("tok-read-only"),
        Some(json!({ "title": "Profil", "body": "<p>Halo</p>" })),
    )
    .await?;
    assert_eq!(s_ro, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn pages_crud_publish_slug_history_301_visibility_guard_and_body_media(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;
    assert_page_auth_guards(&h.app).await?;

    let media_id = insert_test_file(&pool, "image/jpeg", "jpg").await?;
    let body_html = format!(
        "<p>Tentang madrasah</p><img src=\"/portal/public/media/{media_id}\" alt=\"Gedung\"><script>alert(1)</script><p>Informasi lengkap kurikulum dan kegiatan harian santri.</p>"
    );
    let (st_c1, _, c1) = send_json(
        &h.app,
        Method::POST,
        "/portal/pages",
        Some("tok-portal"),
        Some(json!({
            "title": "Tentang Kami",
            "body": body_html,
            "metaTitle": "Meta Awal",
            "metaDescription": "Desk Awal"
        })),
    )
    .await?;
    assert_eq!(st_c1, StatusCode::CREATED);
    let page_id = c1["data"]["id"]
        .as_str()
        .ok_or("missing page id")?
        .to_owned();
    assert_eq!(c1["data"]["slug"], "tentang-kami");
    assert_eq!(c1["data"]["status"], "DRAFT");
    assert!(c1["data"]["publishedAt"].is_null());
    assert!(
        !c1["data"]["body"]
            .as_str()
            .unwrap_or("")
            .contains("<script>")
    );
    assert_media_reachable(&h.app, media_id, false).await?;

    let (st_c2, _, c2) = send_json(
        &h.app,
        Method::POST,
        "/portal/pages",
        Some("tok-portal"),
        Some(json!({ "title": "Tentang Kami", "body": "<p>Duplikat slug</p>" })),
    )
    .await?;
    assert_eq!(st_c2, StatusCode::CREATED);
    assert_eq!(c2["data"]["slug"], "tentang-kami-2");

    let (st_pub_missing, _, _) = send_json(
        &h.app,
        Method::POST,
        "/portal/pages",
        Some("tok-portal"),
        Some(json!({ "title": "Kosong", "body": "<script>bad</script>" })),
    )
    .await?;
    assert_eq!(st_pub_missing, StatusCode::BAD_REQUEST);

    sqlx::query("UPDATE portal_pages SET body = '   ' WHERE id = $1::uuid")
        .bind(c2["data"]["id"].as_str().ok_or("missing c2 id")?)
        .execute(&pool)
        .await?;
    let (st_pub_blank, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!(
            "/portal/pages/{}/publish",
            c2["data"]["id"].as_str().ok_or("c2")?
        ),
        Some("tok-portal"),
        Some(json!({ "version": 0 })),
    )
    .await?;
    assert_eq!(st_pub_blank, StatusCode::BAD_REQUEST);

    let (st_title_only, _, upd_title) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        Some(json!({
            "version": 0,
            "title": "Profil Madrasah",
            "metaTitle": "   ",
            "metaDescription": null
        })),
    )
    .await?;
    assert_eq!(st_title_only, StatusCode::OK);
    assert_eq!(upd_title["data"]["slug"], "tentang-kami");
    assert_eq!(upd_title["data"]["version"], 1);
    assert!(upd_title["data"]["metaTitle"].is_null());
    assert!(upd_title["data"]["metaDescription"].is_null());

    let (st_conflict, _, conflict_body) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        Some(json!({ "version": 0, "title": "Stale" })),
    )
    .await?;
    assert_eq!(st_conflict, StatusCode::CONFLICT);
    assert_eq!(conflict_body["code"], "CONCURRENT_MODIFICATION");

    let (st_pub1, _, pub1) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/pages/{page_id}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 1 })),
    )
    .await?;
    assert_eq!(st_pub1, StatusCode::OK);
    assert_eq!(pub1["data"]["status"], "PUBLISHED");
    let first_published_at = pub1["data"]["publishedAt"]
        .as_str()
        .ok_or("missing publishedAt")?
        .to_owned();
    assert_media_reachable(&h.app, media_id, true).await?;

    let (st_pub_again, _, pub_again) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/pages/{page_id}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 2 })),
    )
    .await?;
    assert_eq!(st_pub_again, StatusCode::OK);
    assert_eq!(pub_again["data"]["publishedAt"], first_published_at);

    let (st_dup_slug, _, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        Some(json!({ "version": 3, "slug": "tentang-kami-2" })),
    )
    .await?;
    assert_eq!(st_dup_slug, StatusCode::CONFLICT);

    let (st_ab, _, ab) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        Some(json!({ "version": 3, "slug": "profil-baru" })),
    )
    .await?;
    assert_eq!(st_ab, StatusCode::OK);
    assert_eq!(ab["data"]["slug"], "profil-baru");

    let (st_301, hdr_301, _) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/pages/tentang-kami",
        None,
        None,
    )
    .await?;
    assert_eq!(st_301, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(
        hdr_301.get(LOCATION.as_str()).map(String::as_str),
        Some("/portal/public/pages/profil-baru")
    );

    let (st_pub_b, _, pub_b) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/pages/profil-baru",
        None,
        None,
    )
    .await?;
    assert_eq!(st_pub_b, StatusCode::OK);
    assert_eq!(pub_b["data"]["metaTitle"], "Profil Madrasah");
    assert_eq!(
        pub_b["data"]["metaDescription"],
        "Tentang madrasah Informasi lengkap kurikulum dan kegiatan harian santri."
    );

    let (st_unpub, _, unpub) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/pages/{page_id}/unpublish"),
        Some("tok-portal"),
        Some(json!({ "version": 4 })),
    )
    .await?;
    assert_eq!(st_unpub, StatusCode::OK);
    assert_eq!(unpub["data"]["status"], "DRAFT");
    assert!(unpub["data"]["publishedAt"].is_null());
    assert_media_reachable(&h.app, media_id, false).await?;

    let (st_hist_unpub, _, _) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/pages/tentang-kami",
        None,
        None,
    )
    .await?;
    assert_eq!(st_hist_unpub, StatusCode::NOT_FOUND);

    let (st_repub, _, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/portal/pages/{page_id}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 5 })),
    )
    .await?;
    assert_eq!(st_repub, StatusCode::OK);
    assert_media_reachable(&h.app, media_id, true).await?;

    let (st_ba, _, ba) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        Some(json!({ "version": 6, "slug": "tentang-kami" })),
    )
    .await?;
    assert_eq!(st_ba, StatusCode::OK);
    assert_eq!(ba["data"]["slug"], "tentang-kami");

    let (st_a_ok, _, a_ok) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/pages/tentang-kami",
        None,
        None,
    )
    .await?;
    assert_eq!(st_a_ok, StatusCode::OK);
    assert_eq!(a_ok["data"]["slug"], "tentang-kami");

    let (st_b_301, hdr_b_301, _) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/pages/profil-baru",
        None,
        None,
    )
    .await?;
    assert_eq!(st_b_301, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(
        hdr_b_301.get(LOCATION.as_str()).map(String::as_str),
        Some("/portal/public/pages/tentang-kami")
    );

    let now = Timestamp::now();
    let search_hits: Vec<PublicSearchPageItemDto> =
        search_public_pages(&pool, "Profil", 5, now).await?;
    assert_eq!(search_hits.len(), 1);
    assert_eq!(search_hits[0].slug, "tentang-kami");
    assert_eq!(
        search_hits[0].summary,
        "Tentang madrasah Informasi lengkap kurikulum dan kegiatan harian santri."
    );
    let sitemap = find_page_sitemap(&pool, now).await?;
    assert_eq!(sitemap.len(), 1);
    let meta: Option<PageMetaRecord> = find_page_meta(&pool, "tentang-kami", now).await?;
    assert!(meta.is_some());
    assert!(find_page_meta(&pool, "profil-baru", now).await?.is_none());
    assert_eq!(search_public_pages(&pool, "   ", 5, now).await?, Vec::new());
    assert_eq!(search_public_pages(&pool, "%", 5, now).await?, Vec::new());

    let (st_rm_media, _, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        Some(json!({
            "version": 7,
            "body": "<p>Hanya teks bersih</p>",
            "metaDescription": "Kata kunci khusus"
        })),
    )
    .await?;
    assert_eq!(st_rm_media, StatusCode::OK);
    assert_media_reachable(&h.app, media_id, false).await?;
    let meta_desc_hits = search_public_pages(&pool, "khusus", 5, now).await?;
    assert_eq!(meta_desc_hits.len(), 1);
    assert_eq!(meta_desc_hits[0].summary, "Kata kunci khusus");

    let (st_del, _, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_list_active, _, list_active) = send_json(
        &h.app,
        Method::GET,
        "/portal/pages",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_list_active, StatusCode::OK);
    assert_eq!(list_active["data"].as_array().map(Vec::len), Some(1));

    let (st_list_all, _, list_all) = send_json(
        &h.app,
        Method::GET,
        "/portal/pages?includeDeleted=true",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_list_all, StatusCode::OK);
    assert_eq!(list_all["data"].as_array().map(Vec::len), Some(2));

    let (st_get_del, _, _) = send_json(
        &h.app,
        Method::GET,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_get_del, StatusCode::NOT_FOUND);
    let (st_pub_del, _, _) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/pages/tentang-kami",
        None,
        None,
    )
    .await?;
    assert_eq!(st_pub_del, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn navigation_crud_destination_xor_reset_reorder_and_public_filtering(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;

    let (st_list0, _, nav0) = send_json(
        &h.app,
        Method::GET,
        "/portal/navigation",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_list0, StatusCode::OK);
    assert_eq!(nav0["data"].as_array().map(Vec::len), Some(5));

    let (_, _, pg_draft) = send_json(
        &h.app,
        Method::POST,
        "/portal/pages",
        Some("tok-portal"),
        Some(json!({ "title": "Visi Misi", "body": "<p>Konten visi</p>" })),
    )
    .await?;
    let page_id = pg_draft["data"]["id"].as_str().ok_or("missing page id")?;

    for bad_payload in [
        json!({ "label": "Zero" }),
        json!({ "label": "Two", "pageId": page_id, "routeKey": "berita" }),
        json!({ "label": "BlankRoute", "routeKey": "   " }),
        json!({ "label": "BadUrl", "externalUrl": "javascript:alert(1)" }),
        json!({ "label": "MissingPage", "pageId": Uuid::new_v4() }),
    ] {
        let (st, _, _) = send_json(
            &h.app,
            Method::POST,
            "/portal/navigation",
            Some("tok-portal"),
            Some(bad_payload),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (st_c_page, _, nav_page) = send_json(
        &h.app,
        Method::POST,
        "/portal/navigation",
        Some("tok-portal"),
        Some(json!({ "label": "Visi Misi", "pageId": page_id })),
    )
    .await?;
    assert_eq!(st_c_page, StatusCode::CREATED);
    let nav_page_id = nav_page["data"]["id"].as_str().ok_or("missing nav id")?;

    let (st_c_ext, _, nav_ext) = send_json(
        &h.app,
        Method::POST,
        "/portal/navigation",
        Some("tok-portal"),
        Some(json!({
            "label": "PPDB",
            "externalUrl": "https://admission.mts241alikhlash.sch.id"
        })),
    )
    .await?;
    assert_eq!(st_c_ext, StatusCode::CREATED);
    let nav_ext_id = nav_ext["data"]["id"].as_str().ok_or("missing nav ext id")?;

    let (st_c_custom, _, nav_custom) = send_json(
        &h.app,
        Method::POST,
        "/portal/navigation",
        Some("tok-portal"),
        Some(json!({ "label": "Kontak", "routeKey": "hubungi-kami" })),
    )
    .await?;
    assert_eq!(st_c_custom, StatusCode::CREATED);
    let nav_custom_id = nav_custom["data"]["id"]
        .as_str()
        .ok_or("missing nav custom")?;

    let (st_pub_before, _, pub_before) =
        send_json(&h.app, Method::GET, "/portal/public/navigation", None, None).await?;
    assert_eq!(st_pub_before, StatusCode::OK);
    let labels_before: Vec<&str> = pub_before["data"]
        .as_array()
        .ok_or("missing pub nav")?
        .iter()
        .filter_map(|item| item["label"].as_str())
        .collect();
    assert!(!labels_before.contains(&"Visi Misi"));
    assert!(labels_before.contains(&"PPDB"));
    assert!(labels_before.contains(&"Kontak"));

    send_json(
        &h.app,
        Method::POST,
        &format!("/portal/pages/{page_id}/publish"),
        Some("tok-portal"),
        Some(json!({ "version": 0 })),
    )
    .await?;

    let (st_pub_after, _, pub_after) =
        send_json(&h.app, Method::GET, "/portal/public/navigation", None, None).await?;
    assert_eq!(st_pub_after, StatusCode::OK);
    let items_after = pub_after["data"].as_array().ok_or("missing items")?;
    let vision = items_after
        .iter()
        .find(|i| i["label"] == "Visi Misi")
        .ok_or("missing visi misi")?;
    assert_eq!(vision["href"], "/visi-misi");
    assert_eq!(vision["isExternal"], false);
    let ppdb = items_after
        .iter()
        .find(|i| i["label"] == "PPDB")
        .ok_or("missing ppdb")?;
    assert_eq!(ppdb["href"], "https://admission.mts241alikhlash.sch.id");
    assert_eq!(ppdb["isExternal"], true);

    let (st_switch, _, switched) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/navigation/{nav_custom_id}"),
        Some("tok-portal"),
        Some(json!({ "externalUrl": "https://wa.me/628123456" })),
    )
    .await?;
    assert_eq!(st_switch, StatusCode::OK);
    assert!(switched["data"]["routeKey"].is_null());
    assert!(switched["data"]["pageId"].is_null());
    assert_eq!(switched["data"]["externalUrl"], "https://wa.me/628123456");

    let (st_label_only, _, label_kept) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/navigation/{nav_custom_id}"),
        Some("tok-portal"),
        Some(json!({ "label": "WhatsApp Madrasah", "isActive": false })),
    )
    .await?;
    assert_eq!(st_label_only, StatusCode::OK);
    assert_eq!(label_kept["data"]["externalUrl"], "https://wa.me/628123456");
    assert_eq!(label_kept["data"]["isActive"], false);

    let (_, _, pub_inactive_hidden) =
        send_json(&h.app, Method::GET, "/portal/public/navigation", None, None).await?;
    assert!(
        !pub_inactive_hidden["data"]
            .as_array()
            .ok_or("missing")?
            .iter()
            .any(|i| i["label"] == "WhatsApp Madrasah")
    );

    send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/navigation/{nav_custom_id}"),
        Some("tok-portal"),
        Some(json!({ "label": "Kontak", "isActive": true })),
    )
    .await?;

    let (st_clear_err, _, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/portal/navigation/{nav_custom_id}"),
        Some("tok-portal"),
        Some(json!({ "externalUrl": null })),
    )
    .await?;
    assert_eq!(st_clear_err, StatusCode::BAD_REQUEST);

    let (st_dup_ord, _, _) = send_json(
        &h.app,
        Method::PATCH,
        "/portal/navigation/order",
        Some("tok-portal"),
        Some(json!({ "itemIds": [nav_ext_id, nav_ext_id] })),
    )
    .await?;
    assert_eq!(st_dup_ord, StatusCode::BAD_REQUEST);

    let (st_unk_ord, _, _) = send_json(
        &h.app,
        Method::PATCH,
        "/portal/navigation/order",
        Some("tok-portal"),
        Some(json!({ "itemIds": [Uuid::new_v4()] })),
    )
    .await?;
    assert_eq!(st_unk_ord, StatusCode::BAD_REQUEST);

    let (st_ord, _, _) = send_json(
        &h.app,
        Method::PATCH,
        "/portal/navigation/order",
        Some("tok-portal"),
        Some(json!({ "itemIds": [nav_custom_id, nav_ext_id, nav_page_id] })),
    )
    .await?;
    assert_eq!(st_ord, StatusCode::NO_CONTENT);

    let (_, _, adm_after_partial) = send_json(
        &h.app,
        Method::GET,
        "/portal/navigation",
        Some("tok-portal"),
        None,
    )
    .await?;
    let all_nav = adm_after_partial["data"]
        .as_array()
        .ok_or("missing all nav")?;
    let mut full_order = vec![
        nav_custom_id.to_owned(),
        nav_ext_id.to_owned(),
        nav_page_id.to_owned(),
    ];
    for item in all_nav {
        let id = item["id"].as_str().ok_or("missing id")?.to_owned();
        if !full_order.contains(&id) {
            full_order.push(id);
        }
    }
    let (st_full_ord, _, _) = send_json(
        &h.app,
        Method::PATCH,
        "/portal/navigation/order",
        Some("tok-portal"),
        Some(json!({ "itemIds": full_order })),
    )
    .await?;
    assert_eq!(st_full_ord, StatusCode::NO_CONTENT);

    let (_, _, pub_reordered) =
        send_json(&h.app, Method::GET, "/portal/public/navigation", None, None).await?;
    let first_three: Vec<&str> = pub_reordered["data"]
        .as_array()
        .ok_or("missing reordered")?
        .iter()
        .take(3)
        .filter_map(|i| i["label"].as_str())
        .collect();
    assert_eq!(first_three, vec!["Kontak", "PPDB", "Visi Misi"]);

    let (st_del, _, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/portal/navigation/{nav_ext_id}"),
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (_, _, pub_after_del) =
        send_json(&h.app, Method::GET, "/portal/public/navigation", None, None).await?;
    assert!(
        !pub_after_del["data"]
            .as_array()
            .ok_or("missing")?
            .iter()
            .any(|i| i["label"] == "PPDB")
    );

    send_json(
        &h.app,
        Method::DELETE,
        &format!("/portal/pages/{page_id}"),
        Some("tok-portal"),
        None,
    )
    .await?;
    let (st_deleted_page_nav, _, _) = send_json(
        &h.app,
        Method::POST,
        "/portal/navigation",
        Some("tok-portal"),
        Some(json!({ "label": "Deleted Page", "pageId": page_id })),
    )
    .await?;
    assert_eq!(st_deleted_page_nav, StatusCode::BAD_REQUEST);
    Ok(())
}

fn valid_editorial_payload(slide_file_id: Option<Uuid>, principal_file_id: Option<Uuid>) -> Value {
    json!({
        "hero": {
            "headline": "Madrasah Unggul Berkarakter",
            "description": "Membentuk generasi berakhlak karimah dan berprestasi.",
            "primaryCtaLabel": "Daftar Sekarang",
            "primaryCtaUrl": "/pendaftaran",
            "slides": [
                {
                    "fileId": slide_file_id,
                    "builtInSrc": "/hero/baiat.webp",
                    "title": "Upacara Bai'at",
                    "caption": "Pembinaan karakter santri",
                    "alt": "Santri mengikuti upacara bai'at"
                }
            ]
        },
        "about": {
            "principalGreetingTitle": "Sambutan Mudir",
            "principalGreetingBody": "  Assalamu'alaikum  ",
            "principalPhotoFileId": principal_file_id,
            "history": "   ",
            "vision": "Mencetak generasi Qur'ani",
            "missions": ["Menghafal Al-Qur'an", "Menguasai Sains"],
            "serviceHours": "Senin - Sabtu 07.00 - 15.00",
            "accreditation": {
                "grade": "A",
                "certificateNumber": "   ",
                "year": 2025
            }
        },
        "highlights": [
            {
                "title": "Tahfidz",
                "description": "Program tahfidz intensif"
            }
        ],
        "gravityPills": ["Tahfidz", "Sains"]
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn school_profile_editorial_defaults_merge_draft_publish_discard_and_live_snapshot(
    pool: PgPool,
) -> TestResult {
    let h = build_harness(pool.clone())?;

    let (st_adm0, _, adm0) = send_json(
        &h.app,
        Method::GET,
        "/portal/school-profile",
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_adm0, StatusCode::OK);
    assert!(adm0["data"]["draft"].is_null());
    assert!(adm0["data"]["published"].is_null());
    assert_eq!(adm0["data"]["hasUnpublishedChanges"], false);
    assert_eq!(
        adm0["data"]["defaults"]["hero"]["headline"],
        "Ilmu syariah, akhlak, dan sains dalam satu keseharian madrasah."
    );
    assert_eq!(
        adm0["data"]["defaults"]["hero"]["primaryCtaUrl"],
        "https://admission.mts241alikhlash.sch.id"
    );
    let default_slides = adm0["data"]["defaults"]["hero"]["slides"]
        .as_array()
        .ok_or("missing default slides")?;
    assert_eq!(default_slides.len(), 7);
    let expected_srcs = [
        "/hero/baiat.webp",
        "/hero/tahfidz.webp",
        "/hero/mabit-rg.webp",
        "/hero/mabit-ug.webp",
        "/hero/rapat-orangtua.webp",
        "/hero/inhouse-training.webp",
        "/hero/rapat-evaluasi.webp",
    ];
    for (idx, src) in expected_srcs.iter().enumerate() {
        assert_eq!(default_slides[idx]["builtInSrc"], *src);
        assert!(default_slides[idx]["fileId"].is_null());
    }
    assert_eq!(
        adm0["data"]["liveSnapshot"]["employee"]["leadership"][0]["userId"],
        h.leader_id.to_string()
    );
    assert!(adm0["data"]["liveSnapshot"]["syncedAt"].is_string());

    let (st_pub0, pub0_headers, pub0) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/school-profile",
        None,
        None,
    )
    .await?;
    assert_eq!(st_pub0, StatusCode::OK);
    assert_eq!(
        pub0_headers.get(CACHE_CONTROL.as_str()).map(String::as_str),
        Some("public, max-age=60, stale-while-revalidate=300")
    );
    assert_eq!(
        pub0["data"]["editorial"]["hero"]["slides"]
            .as_array()
            .map(Vec::len),
        Some(7)
    );
    assert!(pub0["data"]["syncedAt"].is_string());

    let (st_pub_no_draft, _, _) = send_json(
        &h.app,
        Method::POST,
        "/portal/school-profile/publish",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_pub_no_draft, StatusCode::CONFLICT);

    let pdf_id = insert_test_file(&pool, "application/pdf", "pdf").await?;
    let slide_img_id = insert_test_file(&pool, "image/webp", "webp").await?;
    let principal_img_id = insert_test_file(&pool, "image/jpeg", "jpg").await?;

    for bad_url in [
        "javascript:alert(1)",
        "//evil.com/phish",
        "/path\nHeader: x",
        "no-leading-slash",
    ] {
        let mut bad = valid_editorial_payload(None, None);
        bad["hero"]["primaryCtaUrl"] = json!(bad_url);
        let (st, _, _) = send_json(
            &h.app,
            Method::PUT,
            "/portal/school-profile/draft",
            Some("tok-portal"),
            Some(bad),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "should reject url {bad_url}");
    }

    for bad_src in ["/other/baiat.webp", "/hero/../secret.png", "/hero/pic.gif"] {
        let mut bad = valid_editorial_payload(None, None);
        bad["hero"]["slides"][0]["builtInSrc"] = json!(bad_src);
        let (st, _, _) = send_json(
            &h.app,
            Method::PUT,
            "/portal/school-profile/draft",
            Some("tok-portal"),
            Some(bad),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "should reject src {bad_src}");
    }

    let (st_pdf_rej, _, _) = send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(valid_editorial_payload(Some(pdf_id), None)),
    )
    .await?;
    assert_eq!(st_pdf_rej, StatusCode::BAD_REQUEST);

    let (st_missing_rej, _, _) = send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(valid_editorial_payload(Some(Uuid::new_v4()), None)),
    )
    .await?;
    assert_eq!(st_missing_rej, StatusCode::BAD_REQUEST);

    let draft_payload = valid_editorial_payload(Some(slide_img_id), Some(principal_img_id));
    let extracted = extract_editorial_file_ids(&draft_payload);
    assert_eq!(extracted, vec![slide_img_id, principal_img_id]);

    let (st_draft, _, draft_res) = send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(draft_payload),
    )
    .await?;
    assert_eq!(st_draft, StatusCode::OK);
    assert_eq!(draft_res["data"]["hasUnpublishedChanges"], true);
    assert!(draft_res["data"]["draft"]["about"]["history"].is_null());
    assert!(draft_res["data"]["draft"]["about"]["accreditation"]["certificateNumber"].is_null());
    assert_eq!(
        draft_res["data"]["draft"]["about"]["principalGreetingBody"],
        "Assalamu'alaikum"
    );

    let (st_pub_still_default, _, pub_still_default) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/school-profile",
        None,
        None,
    )
    .await?;
    assert_eq!(st_pub_still_default, StatusCode::OK);
    assert_eq!(
        pub_still_default["data"]["editorial"]["hero"]["headline"],
        "Ilmu syariah, akhlak, dan sains dalam satu keseharian madrasah."
    );

    let (st_del_draft_img, _, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/files/{slide_img_id}"),
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_del_draft_img, StatusCode::CONFLICT);
    assert_media_reachable(&h.app, slide_img_id, false).await?;

    let (st_pub, _, pub_res) = send_json(
        &h.app,
        Method::POST,
        "/portal/school-profile/publish",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_pub, StatusCode::OK);
    assert_eq!(pub_res["data"]["hasUnpublishedChanges"], false);
    assert!(pub_res["data"]["draft"].is_null());
    assert_eq!(
        pub_res["data"]["published"]["hero"]["headline"],
        "Madrasah Unggul Berkarakter"
    );

    assert_media_reachable(&h.app, slide_img_id, true).await?;
    assert_media_reachable(&h.app, principal_img_id, true).await?;

    let (st_pub_live, _, pub_live) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/school-profile",
        None,
        None,
    )
    .await?;
    assert_eq!(st_pub_live, StatusCode::OK);
    assert_eq!(
        pub_live["data"]["editorial"]["hero"]["headline"],
        "Madrasah Unggul Berkarakter"
    );
    assert_eq!(
        pub_live["data"]["editorial"]["hero"]["slides"][0]["fileId"],
        slide_img_id.to_string()
    );
    assert_eq!(
        pub_live["data"]["editorial"]["about"]["principalPhotoFileId"],
        principal_img_id.to_string()
    );

    let mut empty_slides = valid_editorial_payload(None, None);
    empty_slides["hero"]["slides"] = json!([]);
    send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(empty_slides),
    )
    .await?;
    let (st_discard, _, discarded) = send_json(
        &h.app,
        Method::POST,
        "/portal/school-profile/discard",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_discard, StatusCode::OK);
    assert_eq!(discarded["data"]["hasUnpublishedChanges"], false);
    assert!(discarded["data"]["draft"].is_null());

    let mut empty_slides_pub = valid_editorial_payload(None, None);
    empty_slides_pub["hero"]["slides"] = json!([]);
    send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(empty_slides_pub),
    )
    .await?;
    send_json(
        &h.app,
        Method::POST,
        "/portal/school-profile/publish",
        Some("tok-portal"),
        None,
    )
    .await?;
    let (_, _, pub_empty_slides) = send_json(
        &h.app,
        Method::GET,
        "/portal/public/school-profile",
        None,
        None,
    )
    .await?;
    assert_eq!(
        pub_empty_slides["data"]["editorial"]["hero"]["slides"]
            .as_array()
            .map(Vec::len),
        Some(0)
    );
    assert_media_reachable(&h.app, slide_img_id, false).await?;

    sqlx::query("UPDATE portal_school_profiles SET published = $1 WHERE key = 'default'")
        .bind(json!({ "hero": { "headline": "Parsial" } }))
        .execute(&pool)
        .await?;
    let _ = sqlx::query("UPDATE portal_school_profiles SET updated_at = $1 WHERE key = 'default'")
        .bind(jiff_sqlx::Timestamp::from(
            Timestamp::now() + SignedDuration::from_secs(1),
        ))
        .execute(&pool)
        .await?;
    send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(valid_editorial_payload(None, None)),
    )
    .await?;
    let (_, _, merged_adm) = send_json(
        &h.app,
        Method::GET,
        "/portal/school-profile",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(
        merged_adm["data"]["published"]["hero"]["headline"],
        "Parsial"
    );
    assert_eq!(
        merged_adm["data"]["published"]["hero"]["slides"]
            .as_array()
            .map(Vec::len),
        Some(7)
    );

    sqlx::query("UPDATE portal_school_profiles SET published = $1 WHERE key = 'default'")
        .bind(json!({ "hero": { "headline": "" } }))
        .execute(&pool)
        .await?;
    let (_, _, corrupt_adm) = send_json(
        &h.app,
        Method::GET,
        "/portal/school-profile",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(
        corrupt_adm["data"]["published"]["hero"]["headline"],
        "Ilmu syariah, akhlak, dan sains dalam satu keseharian madrasah."
    );

    let mut bad_year = valid_editorial_payload(None, None);
    bad_year["about"]["accreditation"]["year"] = json!(1949);
    let (st_year, _, _) = send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(bad_year),
    )
    .await?;
    assert_eq!(st_year, StatusCode::BAD_REQUEST);

    let mut case_src = valid_editorial_payload(None, None);
    case_src["hero"]["slides"][0]["builtInSrc"] = json!("/HERO/Banner_1.AVIF");
    let (st_case_src, _, _) = send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(case_src),
    )
    .await?;
    assert_eq!(st_case_src, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn school_profile_image_upload_and_admin_media_stream(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone())?;

    let (st_pdf, _) = send_upload(
        &h.app,
        "/portal/school-profile/images",
        Some("tok-portal"),
        "doc.pdf",
        "application/pdf",
        SAMPLE_PDF,
    )
    .await?;
    assert_eq!(st_pdf, StatusCode::BAD_REQUEST);

    let (st_ro, _) = send_upload(
        &h.app,
        "/portal/school-profile/images",
        Some("tok-read-only"),
        "hero.jpg",
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    assert_eq!(st_ro, StatusCode::FORBIDDEN);

    for (name, mime, bytes) in [
        ("hero.jpg", "image/jpeg", SAMPLE_JPEG),
        ("hero.png", "image/png", SAMPLE_PNG),
        ("hero.webp", "image/webp", SAMPLE_WEBP),
        ("hero.gif", "image/gif", SAMPLE_GIF),
    ] {
        let (st, res) = send_upload(
            &h.app,
            "/portal/school-profile/images",
            Some("tok-portal"),
            name,
            mime,
            bytes,
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(res["data"]["mimeType"], mime);
        assert!(
            res["data"]["storageKey"]
                .as_str()
                .unwrap_or("")
                .starts_with("portal/files/general/")
        );
    }

    let mut large_jpeg = SAMPLE_JPEG.to_vec();
    large_jpeg.resize(2 * 1024 * 1024, 0);
    let (st_2mb, _) = send_upload(
        &h.app,
        "/portal/school-profile/images",
        Some("tok-portal"),
        "large.jpg",
        "image/jpeg",
        &large_jpeg,
    )
    .await?;
    assert_eq!(st_2mb, StatusCode::CREATED);

    let (_, img_res) = send_upload(
        &h.app,
        "/portal/school-profile/images",
        Some("tok-portal"),
        "slide.png",
        "image/png",
        SAMPLE_PNG,
    )
    .await?;
    let file_id = Uuid::parse_str(img_res["data"]["id"].as_str().ok_or("missing file id")?)?;

    let (_, principal_res) = send_upload(
        &h.app,
        "/portal/school-profile/images",
        Some("tok-portal"),
        "principal.jpg",
        "image/jpeg",
        SAMPLE_JPEG,
    )
    .await?;
    let principal_id = Uuid::parse_str(
        principal_res["data"]["id"]
            .as_str()
            .ok_or("missing principal id")?,
    )?;

    let (st_unlinked, _, _) = send_json(
        &h.app,
        Method::GET,
        &format!("/portal/school-profile/media/{file_id}"),
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_unlinked, StatusCode::NOT_FOUND);

    send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(valid_editorial_payload(Some(file_id), Some(principal_id))),
    )
    .await?;

    let req = Request::builder()
        .method(Method::GET)
        .uri(format!(
            "/portal/school-profile/media/{file_id}?variant=preview"
        ))
        .header(AUTHORIZATION, "Bearer tok-read-only")
        .body(Body::empty())?;
    let resp = h.app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    assert_eq!(
        resp.headers()
            .get(X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        resp.headers()
            .get(CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    let body = to_bytes(resp.into_body(), 1024 * 1024).await?;
    assert_eq!(body.as_ref(), SAMPLE_PNG);

    let (st_principal_ok, _, _) = send_json(
        &h.app,
        Method::GET,
        &format!("/portal/school-profile/media/{principal_id}"),
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_principal_ok, StatusCode::OK);

    send_json(
        &h.app,
        Method::POST,
        "/portal/school-profile/discard",
        Some("tok-portal"),
        None,
    )
    .await?;
    let (st_after_discard, _, _) = send_json(
        &h.app,
        Method::GET,
        &format!("/portal/school-profile/media/{file_id}"),
        Some("tok-read-only"),
        None,
    )
    .await?;
    assert_eq!(st_after_discard, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn school_profile_publish_validates_images_on_single_connection_pool_without_deadlock(
    pool: PgPool,
) -> TestResult {
    let single_pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(2))
        .connect_with((*pool.connect_options()).clone())
        .await?;
    let h = build_harness(single_pool.clone())?;
    let slide_img_id = insert_test_file(&single_pool, "image/png", "png").await?;

    let (st_draft, _, _) = send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(valid_editorial_payload(Some(slide_img_id), None)),
    )
    .await?;
    assert_eq!(st_draft, StatusCode::OK);

    let (st_pub, _, pub_res) = send_json(
        &h.app,
        Method::POST,
        "/portal/school-profile/publish",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_pub, StatusCode::OK);
    assert_eq!(
        pub_res["data"]["published"]["hero"]["slides"][0]["fileId"],
        slide_img_id.to_string()
    );

    let deleted_later_id = insert_test_file(&single_pool, "image/jpeg", "jpg").await?;
    send_json(
        &h.app,
        Method::PUT,
        "/portal/school-profile/draft",
        Some("tok-portal"),
        Some(valid_editorial_payload(Some(deleted_later_id), None)),
    )
    .await?;
    sqlx::query("UPDATE files SET deleted_at = NOW() WHERE id = $1")
        .bind(deleted_later_id)
        .execute(&single_pool)
        .await?;
    let (st_pub_deleted, _, _) = send_json(
        &h.app,
        Method::POST,
        "/portal/school-profile/publish",
        Some("tok-portal"),
        None,
    )
    .await?;
    assert_eq!(st_pub_deleted, StatusCode::BAD_REQUEST);
    Ok(())
}

#[test]
fn pages_and_school_profile_openapi_contains_expected_paths_and_schemas() -> TestResult {
    #[derive(OpenApi)]
    #[openapi(info(title = "Portal Test"))]
    struct RootApi;

    let mut doc = RootApi::openapi();
    merge_openapi(&mut doc);
    let json = serde_json::to_value(&doc)?;
    let paths = json["paths"].as_object().ok_or("missing paths")?;
    for expected in [
        "/portal/pages",
        "/portal/pages/{id}",
        "/portal/pages/{id}/publish",
        "/portal/pages/{id}/unpublish",
        "/portal/navigation",
        "/portal/navigation/order",
        "/portal/navigation/{id}",
        "/portal/public/navigation",
        "/portal/public/pages/{slug}",
        "/portal/school-profile",
        "/portal/school-profile/draft",
        "/portal/school-profile/publish",
        "/portal/school-profile/discard",
        "/portal/school-profile/images",
        "/portal/school-profile/media/{fileId}",
        "/portal/public/school-profile",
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
        "PortalPageDto",
        "PublicPageDto",
        "NavItemDto",
        "PublicNavItemDto",
        "SchoolProfileEditorialDto",
        "AdminSchoolProfileDto",
        "PublicSchoolProfileDto",
        "SchoolLiveSnapshotDto",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }
    Ok(())
}
