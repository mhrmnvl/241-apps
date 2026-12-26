use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use employee_service::app::build_router;
use employee_service::clients::academic_lookup::HttpAcademicLookup;
use employee_service::clients::account_provisioning::HttpAccountProvisioning;
use employee_service::clients::presence_lookup::HttpPresenceLookup;
use employee_service::state::EmployeeState;
use serde_json::Value;
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::password::PasswordHasher;
use service_kit::profiles::{FullProfile, ProfileBatchClient};
use service_kit::service_client::ServiceClient;
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) const TOKEN: &str = "prov-123";

pub(crate) fn build_app(pool: PgPool, uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let timeout = Duration::from_secs(3);
    let client = ServiceClient::new(http.clone(), TOKEN.to_owned(), timeout);
    Ok(build_router(EmployeeState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: TOKEN.to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            uri,
            TOKEN.to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            uri,
            TOKEN.to_owned(),
            timeout,
        )),
        password_hasher: Arc::new(PasswordHasher::new(2)),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            ServiceClient::new(http, TOKEN.to_owned(), timeout),
            uri,
        )),
        profile_lookup: Arc::new(ProfileBatchClient::<FullProfile>::new(
            client.clone(),
            uri.to_owned(),
            Duration::ZERO,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), uri)),
        presence_lookup: Arc::new(HttpPresenceLookup::new(client, uri)),
    }))
}

pub(crate) async fn send_json(
    app: &Router,
    token: &str,
    verb: Method,
    uri: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(verb)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 2 * 1024 * 1024).await?;
    Ok((
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    ))
}
