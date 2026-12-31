use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use jiff::Timestamp;
use portal_service::app::build_router;
use portal_service::clients::employee_directory::EmployeeDirectory;
use portal_service::clients::school_snapshot::{SchoolSnapshot, SchoolSnapshotPort};
use portal_service::config::PortalConfig;
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::{PortalState, S3PresignConfig};
use serde_json::{Value, json};
use service_kit::audit_log::{AuditLogClient, AuditLogEntry};
use service_kit::error::AppError;
use service_kit::identity::{Identity, IdentityPort};
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use crate::common::{FakeProfileLookup, no_admission, no_employees, no_library};

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;
pub(crate) type Answer = Result<(StatusCode, Value), Box<dyn std::error::Error>>;

pub(crate) const STORY_EDITOR: &str = "portal-stories.read,portal-stories.create,portal-stories.update,portal-stories.delete,portal-stories.publish";
pub(crate) const MESSAGE_EDITOR: &str = "portal-employee-messages.read,portal-employee-messages.create,portal-employee-messages.update,portal-employee-messages.delete,portal-employee-messages.publish";
pub(crate) const WORK_EDITOR: &str = "portal-works.read,portal-works.create,portal-works.update,portal-works.delete,portal-works.publish,files.delete,portal-posts.read";

struct PermissionsInToken;

#[async_trait]
impl IdentityPort for PermissionsInToken {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(Some(Identity {
            user_id: Uuid::new_v4().to_string(),
            username: "editor".to_owned(),
            session_id: Uuid::new_v4().to_string(),
            roles: Vec::new(),
            permissions: access_token.split(',').map(str::to_owned).collect(),
        }))
    }
}

struct Outside;

#[async_trait]
impl AuditLogClient for Outside {
    async fn create(&self, _entry: AuditLogEntry) -> Result<(), AppError> {
        Ok(())
    }
}

#[async_trait]
impl ObjectStoragePort for Outside {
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

#[async_trait]
impl SchoolSnapshotPort for Outside {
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

pub(crate) fn build_app(pool: PgPool) -> Result<Router, Box<dyn std::error::Error>> {
    build_app_with(pool, no_employees())
}

pub(crate) fn build_app_with(
    pool: PgPool,
    employee_directory: Arc<EmployeeDirectory>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let env = HashMap::from([
        ("DATABASE_URL", "postgresql://u:p@localhost/portal"),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:4100"),
        (
            "PROVISIONING_SERVICE_TOKEN",
            "prov-tokprov-tokprov-tokprov-tok",
        ),
        ("S3_ENDPOINT", "http://127.0.0.1:9000"),
        ("S3_BUCKET", "portal-bucket"),
        ("S3_ACCESS_KEY_ID", "ak-test"),
        ("S3_SECRET_ACCESS_KEY", "sk-test"),
    ]);
    let cfg = PortalConfig::from_env_with(|key| env.get(key).map(|value| (*value).to_owned()))?;
    Ok(build_router(PortalState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(PermissionsInToken),
        audit_log: Arc::new(Outside),
        storage: Arc::new(Outside),
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup: Arc::new(FakeProfileLookup::new(Uuid::new_v4(), "Editor")),
        school_snapshot: Arc::new(Outside),
        employee_directory,
        admission_info: no_admission(),
        library_shelf: no_library(),
        public_cache: PublicCache::new(cfg.portal_public_cache_ttl, 512),
        portal_base_url: cfg.portal_base_url,
    }))
}

pub(crate) async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    permissions: Option<&str>,
    body: Option<Value>,
) -> Answer {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(permissions) = permissions {
        request = request.header(AUTHORIZATION, format!("Bearer {permissions}"));
    }
    let body = match body {
        Some(value) => {
            request = request.header(CONTENT_TYPE, "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = app.clone().oneshot(request.body(body)?).await?;
    let status = response.status();
    let raw = to_bytes(response.into_body(), 2 * 1024 * 1024).await?;
    Ok((status, serde_json::from_slice(&raw).unwrap_or(Value::Null)))
}

pub(crate) async fn see(app: &Router, uri: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, body) = send(app, Method::GET, uri, None, None).await?;
    assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    Ok(body)
}

pub(crate) struct Editor<'a> {
    pub app: &'a Router,
    pub list: &'a str,
    pub permissions: &'a str,
}

impl Editor<'_> {
    pub(crate) async fn create(&self, body: Value) -> Answer {
        self.send(Method::POST, "", Some(body)).await
    }

    pub(crate) async fn send(&self, method: Method, path: &str, body: Option<Value>) -> Answer {
        let uri = format!("{}{path}", self.list);
        send(self.app, method, &uri, Some(self.permissions), body).await
    }

    pub(crate) async fn add(&self, body: Value) -> Result<String, Box<dyn std::error::Error>> {
        let (status, created) = self.create(body).await?;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        assert_eq!(created["data"]["status"], "DRAFT");
        Ok(created["data"]["id"]
            .as_str()
            .ok_or("id missing")?
            .to_owned())
    }

    pub(crate) async fn step(&self, id: &str, step: &str, version: i32) -> Answer {
        let path = format!("/{id}/{step}");
        self.send(Method::POST, &path, Some(json!({ "version": version })))
            .await
    }

    pub(crate) async fn publish_new(
        &self,
        body: Value,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let id = self.add(body).await?;
        let (status, published) = self.step(&id, "publish", 0).await?;
        assert_eq!(status, StatusCode::OK, "{published}");
        Ok(id)
    }
}

pub(crate) async fn add_file(pool: &PgPool, mime_type: &str) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO files (id, filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ($1, 'work', 'work', $2, 1234, 'portal/files/Umum/' || $1::text)",
    )
    .bind(id)
    .bind(mime_type)
    .execute(pool)
    .await?;
    Ok(id)
}
