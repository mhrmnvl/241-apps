mod common;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use jiff::Timestamp;
use portal_service::app::build_router;
use portal_service::clients::school_snapshot::{SchoolSnapshot, SchoolSnapshotPort};
use portal_service::config::PortalConfig;
use portal_service::openapi::build_openapi_document;
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::{PortalState, S3PresignConfig};
use serde_json::{Map, Value, json};
use service_kit::audit_log::{AuditLogClient, AuditLogEntry};
use service_kit::error::AppError;
use service_kit::identity::{Identity, IdentityPort};
use service_kit::profiles::{NameProfile, ProfileLookup};
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const HTTP_METHODS: [&str; 7] = ["get", "post", "put", "patch", "delete", "head", "options"];

const EXPECTED_OPERATIONS: [(&str, &str); 117] = [
    ("get", "/health"),
    ("post", "/files/upload"),
    ("get", "/files"),
    ("delete", "/files/{id}"),
    ("get", "/portal/media"),
    ("get", "/portal/media/{fileId}/usage"),
    ("get", "/portal/public/media/{fileId}"),
    ("get", "/portal/categories"),
    ("post", "/portal/categories"),
    ("patch", "/portal/categories/{id}"),
    ("delete", "/portal/categories/{id}"),
    ("get", "/portal/public/categories"),
    ("get", "/portal/tags"),
    ("post", "/portal/tags"),
    ("patch", "/portal/tags/{id}"),
    ("delete", "/portal/tags/{id}"),
    ("get", "/portal/public/tags"),
    ("get", "/portal/posts"),
    ("post", "/portal/posts"),
    ("get", "/portal/posts/{id}"),
    ("patch", "/portal/posts/{id}"),
    ("delete", "/portal/posts/{id}"),
    ("get", "/portal/posts/{id}/preview"),
    ("post", "/portal/posts/{id}/publish"),
    ("post", "/portal/posts/{id}/unpublish"),
    ("post", "/portal/posts/{id}/archive"),
    ("post", "/portal/posts/{id}/pin"),
    ("post", "/portal/posts/{id}/restore"),
    ("get", "/portal/public/posts"),
    ("get", "/portal/public/posts/{type}/{slug}"),
    ("get", "/portal/public/posts/{type}/{slug}/related"),
    ("get", "/portal/albums"),
    ("post", "/portal/albums"),
    ("get", "/portal/albums/{id}"),
    ("patch", "/portal/albums/{id}"),
    ("delete", "/portal/albums/{id}"),
    ("post", "/portal/albums/{id}/photos"),
    ("patch", "/portal/albums/{id}/photos/order"),
    ("patch", "/portal/albums/{id}/photos/{photoId}"),
    ("delete", "/portal/albums/{id}/photos/{photoId}"),
    ("post", "/portal/albums/{id}/publish"),
    ("post", "/portal/albums/{id}/unpublish"),
    ("get", "/portal/public/albums"),
    ("get", "/portal/public/prayer-calendar"),
    ("get", "/portal/public/prayer-calendar/{year}/{month}"),
    ("get", "/portal/public/albums/{slug}"),
    ("get", "/portal/agenda"),
    ("post", "/portal/agenda"),
    ("get", "/portal/agenda/{id}"),
    ("patch", "/portal/agenda/{id}"),
    ("delete", "/portal/agenda/{id}"),
    ("post", "/portal/agenda/{id}/publish"),
    ("post", "/portal/agenda/{id}/unpublish"),
    ("post", "/portal/agenda/{id}/archive"),
    ("post", "/portal/agenda/{id}/restore"),
    ("get", "/portal/public/agenda"),
    ("get", "/portal/public/agenda/{slug}"),
    ("get", "/portal/pages"),
    ("post", "/portal/pages"),
    ("get", "/portal/pages/{id}"),
    ("patch", "/portal/pages/{id}"),
    ("delete", "/portal/pages/{id}"),
    ("post", "/portal/pages/{id}/publish"),
    ("post", "/portal/pages/{id}/unpublish"),
    ("get", "/portal/navigation"),
    ("post", "/portal/navigation"),
    ("patch", "/portal/navigation/order"),
    ("patch", "/portal/navigation/{id}"),
    ("delete", "/portal/navigation/{id}"),
    ("get", "/portal/public/navigation"),
    ("get", "/portal/public/pages/{slug}"),
    ("get", "/portal/school-profile"),
    ("put", "/portal/school-profile/draft"),
    ("post", "/portal/school-profile/publish"),
    ("post", "/portal/school-profile/discard"),
    ("post", "/portal/school-profile/images"),
    ("get", "/portal/school-profile/media/{fileId}"),
    ("get", "/portal/public/school-profile"),
    ("get", "/portal/homepage/sections"),
    ("patch", "/portal/homepage/sections/{key}"),
    ("get", "/portal/public/homepage"),
    ("get", "/portal/public/search"),
    ("get", "/portal/public/meta"),
    ("get", "/portal/public/sitemap"),
    ("get", "/portal/stories"),
    ("post", "/portal/stories"),
    ("get", "/portal/stories/{id}"),
    ("patch", "/portal/stories/{id}"),
    ("delete", "/portal/stories/{id}"),
    ("post", "/portal/stories/{id}/publish"),
    ("post", "/portal/stories/{id}/unpublish"),
    ("post", "/portal/stories/{id}/archive"),
    ("post", "/portal/stories/{id}/restore"),
    ("get", "/portal/public/stories"),
    ("get", "/portal/employee-messages"),
    ("post", "/portal/employee-messages"),
    ("get", "/portal/employee-messages/employees"),
    ("get", "/portal/employee-messages/{id}"),
    ("patch", "/portal/employee-messages/{id}"),
    ("delete", "/portal/employee-messages/{id}"),
    ("post", "/portal/employee-messages/{id}/publish"),
    ("post", "/portal/employee-messages/{id}/unpublish"),
    ("post", "/portal/employee-messages/{id}/archive"),
    ("post", "/portal/employee-messages/{id}/restore"),
    ("get", "/portal/public/employee-messages"),
    ("get", "/portal/works"),
    ("post", "/portal/works"),
    ("get", "/portal/works/{id}"),
    ("patch", "/portal/works/{id}"),
    ("delete", "/portal/works/{id}"),
    ("post", "/portal/works/{id}/publish"),
    ("post", "/portal/works/{id}/unpublish"),
    ("post", "/portal/works/{id}/archive"),
    ("post", "/portal/works/{id}/restore"),
    ("get", "/portal/public/works"),
    ("get", "/portal/public/admission"),
    ("get", "/portal/public/library-titles"),
];

fn canonicalize(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> =
                map.into_iter().map(|(k, v)| (k, canonicalize(v))).collect();
            let mut out = Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(canonicalize).collect()),
        other => other,
    }
}

fn assert_base_schemas_and_oneof(schemas: &Map<String, Value>) -> TestResult {
    for base in [
        "ErrorEnvelope",
        "PaginationMeta",
        "SortOrder",
        "HealthResponse",
        "HealthInfo",
        "HealthStatusDetail",
        "FileUsageReference",
    ] {
        assert!(schemas.contains_key(base), "missing base schema {base}");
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
fn openapi_document_is_deterministic_contains_all_expected_paths_and_typed_homepage_oneof()
-> TestResult {
    let first = build_openapi_document();
    assert_eq!(first.info.title, "241 Portal Service API");
    assert_eq!(first.info.version, env!("CARGO_PKG_VERSION"));

    let first_json = canonicalize(serde_json::to_value(&first)?);
    let second_json = canonicalize(serde_json::to_value(build_openapi_document())?);
    assert_eq!(
        serde_json::to_string_pretty(&first_json)?,
        serde_json::to_string_pretty(&second_json)?
    );

    let paths = first_json["paths"].as_object().ok_or("missing paths")?;
    for excluded in ["/sitemap.xml", "/robots.txt", "/", "/{*path}"] {
        assert!(!paths.contains_key(excluded), "excluded route {excluded}");
    }
    let mut actual_ops = BTreeSet::new();
    for (route, item) in paths {
        let obj = item.as_object().ok_or("path item must be object")?;
        for method in HTTP_METHODS {
            if obj.contains_key(method) {
                actual_ops.insert((method.to_owned(), route.clone()));
            }
        }
    }
    let expected_ops: BTreeSet<(String, String)> = EXPECTED_OPERATIONS
        .iter()
        .map(|(m, p)| ((*m).to_owned(), (*p).to_owned()))
        .collect();
    assert_eq!(actual_ops, expected_ops);

    let schemas = first_json["components"]["schemas"]
        .as_object()
        .ok_or("missing schemas")?;
    assert_base_schemas_and_oneof(schemas)
}

#[test]
fn openapi_contract_file_matches_emitted_document() -> TestResult {
    let canonical = canonicalize(serde_json::to_value(build_openapi_document())?);
    let expected = format!("{}\n", serde_json::to_string_pretty(&canonical)?);
    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("contracts/portal/openapi.json");
    let actual = fs::read_to_string(&contract_path)?;
    assert_eq!(actual, expected);
    Ok(())
}

struct FakeIdentity {
    tokens: HashMap<String, Identity>,
}

impl FakeIdentity {
    fn new(user_id: Uuid) -> Self {
        let tokens = HashMap::from([(
            "tok-admin".to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: "portal-admin".to_owned(),
                session_id: Uuid::new_v4().to_string(),
                roles: Vec::new(),
                permissions: vec![
                    "portal-albums.read".to_owned(),
                    "portal-albums.create".to_owned(),
                    "portal-albums.update".to_owned(),
                    "portal-pages.read".to_owned(),
                    "portal-pages.update".to_owned(),
                ],
            },
        )]);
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

struct NoopProfiles;

#[async_trait]
impl ProfileLookup<NameProfile> for NoopProfiles {
    async fn find_by_user_ids(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, NameProfile>, AppError> {
        Ok(HashMap::new())
    }
}

struct NoopSnapshot;

#[async_trait]
impl SchoolSnapshotPort for NoopSnapshot {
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

fn build_test_router(pool: PgPool) -> Result<Router, Box<dyn std::error::Error>> {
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
    let state = PortalState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(FakeIdentity::new(Uuid::new_v4())),
        audit_log: Arc::new(NoopAudit),
        storage: Arc::new(NoopStorage),
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup: Arc::new(NoopProfiles),
        employee_directory: common::no_employees(),
        admission_info: common::no_admission(),
        library_shelf: common::no_library(),
        school_snapshot: Arc::new(NoopSnapshot),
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

async fn insert_test_file(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, $2, 'foto.jpg', 'image/jpeg', 1234, $3)",
    )
    .bind(id)
    .bind(format!("{id}.jpg"))
    .bind(format!("portal/files/Umum/{id}.jpg"))
    .execute(pool)
    .await?;
    Ok(id)
}

async fn assert_navigation_order_precedence(app: &Router) -> TestResult {
    let (s_list, list) = send_json(
        app,
        Method::GET,
        "/portal/navigation",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(s_list, StatusCode::OK);
    let items = list["data"].as_array().ok_or("missing nav items")?;
    let first_id = items[0]["id"].as_str().ok_or("missing first nav id")?;
    let second_id = items[1]["id"].as_str().ok_or("missing second nav id")?;

    let (s_ord, _) = send_json(
        app,
        Method::PATCH,
        "/portal/navigation/order",
        Some("tok-admin"),
        Some(json!({ "itemIds": [second_id, first_id] })),
    )
    .await?;
    assert_eq!(s_ord, StatusCode::NO_CONTENT);

    let (_, after) = send_json(
        app,
        Method::GET,
        "/portal/navigation",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(after["data"][0]["id"], second_id);
    assert_eq!(after["data"][1]["id"], first_id);

    let (s_bad, _) = send_json(
        app,
        Method::PATCH,
        "/portal/navigation/not-a-uuid",
        Some("tok-admin"),
        Some(json!({ "label": "X" })),
    )
    .await?;
    assert_eq!(s_bad, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn add_album_photo(
    app: &Router,
    album_id: &str,
    file_id: Uuid,
    alt_text: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let (status, photo) = send_json(
        app,
        Method::POST,
        &format!("/portal/albums/{album_id}/photos"),
        Some("tok-admin"),
        Some(json!({ "fileId": file_id, "altText": alt_text })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(photo["data"]["id"]
        .as_str()
        .ok_or("missing photo id")?
        .to_owned())
}

async fn assert_album_photos_order_precedence(app: &Router, pool: &PgPool) -> TestResult {
    let (s_al, al) = send_json(
        app,
        Method::POST,
        "/portal/albums",
        Some("tok-admin"),
        Some(json!({ "title": "Album Urutan", "eventDate": "2026-12-10" })),
    )
    .await?;
    assert_eq!(s_al, StatusCode::CREATED);
    let album_id = al["data"]["id"].as_str().ok_or("missing album id")?;
    let p1_id = add_album_photo(app, album_id, insert_test_file(pool).await?, "Foto satu").await?;
    let p2_id = add_album_photo(app, album_id, insert_test_file(pool).await?, "Foto dua").await?;

    let (s_ord, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{album_id}/photos/order"),
        Some("tok-admin"),
        Some(json!({ "photoIds": [p2_id, p1_id] })),
    )
    .await?;
    assert_eq!(s_ord, StatusCode::NO_CONTENT);

    let (_, detail) = send_json(
        app,
        Method::GET,
        &format!("/portal/albums/{album_id}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(detail["data"]["photos"][0]["id"], p2_id);
    assert_eq!(detail["data"]["photos"][1]["id"], p1_id);

    let (s_bad, _) = send_json(
        app,
        Method::PATCH,
        &format!("/portal/albums/{album_id}/photos/not-a-uuid"),
        Some("tok-admin"),
        Some(json!({ "altText": "X" })),
    )
    .await?;
    assert_eq!(s_bad, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn static_routes_take_precedence_over_parameterized_routes(pool: PgPool) -> TestResult {
    let app = build_test_router(pool.clone())?;
    let (s_health, health) = send_json(&app, Method::GET, "/health", None, None).await?;
    assert_eq!(s_health, StatusCode::OK);
    assert_eq!(health["status"], "ok");

    assert_navigation_order_precedence(&app).await?;
    assert_album_photos_order_precedence(&app, &pool).await
}
