use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use counseling_service::app::build_router;
use counseling_service::clients::academic_lookup::HttpAcademicLookup;
use counseling_service::clients::employee_lookup::HttpEmployeeLookup;
use counseling_service::clients::profile_lookup::HttpProfileLookup;
use counseling_service::clients::student_lookup::HttpStudentLookup;
use counseling_service::state::CounselingState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct NoStorage;

#[async_trait]
impl ObjectStoragePort for NoStorage {
    async fn put(&self, _: &str, _: Vec<u8>, _: &str) -> Result<(), AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn get(&self, _: &str) -> Result<StoredObject, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn delete(&self, _: &str) -> Result<(), AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }
}

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = CounselingState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-123".to_owned(),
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
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage: Arc::new(NoStorage),
        student_lookup: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(client.clone(), mock_uri.to_owned())),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            client,
            mock_uri.to_owned(),
            Duration::ZERO,
        )),
    };
    Ok(build_router(state))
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

async fn send_get(
    app: &Router,
    uri: &str,
    bearer: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(Method::GET).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(req.body(Body::empty())?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

#[sqlx::test(migrations = "./migrations")]
async fn counseling_search_matches_wildcard_characters_literally(pool: PgPool) -> TestResult {
    for (code, title) in [("ET-201", "Baju_olahraga"), ("ET-202", "Baju batik")] {
        sqlx::query("INSERT INTO ethics_rules (code, article, title, description, severity, points) VALUES ($1, 'Pasal 9', $2, 'Seragam', 'LIGHT', 1)")
            .bind(code)
            .bind(title)
            .execute(&pool)
            .await?;
    }
    let mock = MockServer::start().await;
    mount_identity(&mock, "tok", Uuid::new_v4(), &["counseling-ethics.read"]).await;
    let app = make_app(pool, &mock.uri())?;
    let (status, body) = send_get(&app, "/counseling-ethics?search=_", Some("tok")).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["title"], "Baju_olahraga");
    Ok(())
}
