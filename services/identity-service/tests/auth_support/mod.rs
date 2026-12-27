use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{CONTENT_TYPE, HOST, ORIGIN};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use identity_service::config::IdentityConfig;
use identity_service::modules::auth;
use identity_service::state::IdentityState;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

pub(crate) const PROV_TOKEN: &str = "test-provisioning-token-32-chars!!";

pub(crate) fn test_config() -> Result<IdentityConfig, Box<dyn std::error::Error>> {
    let map = HashMap::from([
        ("DATABASE_URL".to_owned(), "postgresql://mts241:mts241@127.0.0.1:5433/postgres".to_owned()),
        ("NODE_ENV".to_owned(), "development".to_owned()),
        ("JWT_SECRET".to_owned(), "test-jwt-secret-key-at-least-32-bytes".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN".to_owned(), PROV_TOKEN.to_owned()),
        ("FRONTEND_URL".to_owned(), "http://localhost:5180".to_owned()),
        ("SSO_ACCOUNTS_ORIGIN".to_owned(), "http://localhost:5180".to_owned()),
        (
            "SSO_APPS".to_owned(),
            "account=http://localhost:5180/oauth/callback,library=http://localhost:5183/oauth/callback,counseling=http://localhost:5185/oauth/callback,correspondence=http://localhost:5184/oauth/callback,admission=http://localhost:5186/oauth/callback,portal=http://localhost:5187/oauth/callback".to_owned(),
        ),
    ]);
    Ok(IdentityConfig::from_map(&map)?)
}

pub(crate) fn build_auth_app(
    pool: PgPool,
) -> Result<(Router, IdentityState), Box<dyn std::error::Error>> {
    let state = IdentityState::from_config(pool, test_config()?, reqwest::Client::new());
    let app = auth::router().with_state(state.clone());
    Ok((app, state))
}

pub(crate) async fn seed_user(
    pool: &PgPool,
    username: &str,
    password_hash: Option<&str>,
    role_code: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, is_active) VALUES ($1, $2, $3, true)",
    )
    .bind(id)
    .bind(username)
    .bind(password_hash)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = $2",
    )
    .bind(id)
    .bind(role_code)
    .execute(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn post_json(
    app: &Router,
    uri: &str,
    body: &Value,
    extra: &[(&str, &str)],
) -> Result<(StatusCode, HeaderMap, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json")
        .header(HOST, "localhost:3000")
        .header(ORIGIN, "http://localhost:5180");
    for (k, v) in extra {
        builder = builder.header(*k, *v);
    }
    let resp = app
        .clone()
        .oneshot(builder.body(Body::from(body.to_string()))?)
        .await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, headers, json))
}
