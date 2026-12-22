use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request, StatusCode};
use identity_service::config::IdentityConfig;
use identity_service::modules::profiles;
use identity_service::state::IdentityState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "test-provisioning-token-32-chars!!";

fn base_cfg() -> Result<IdentityConfig, Box<dyn std::error::Error>> {
    let map = HashMap::from([
        (
            "DATABASE_URL".to_owned(),
            "postgresql://mts241:mts241@127.0.0.1:5433/postgres".to_owned(),
        ),
        ("NODE_ENV".to_owned(), "development".to_owned()),
        (
            "JWT_SECRET".to_owned(),
            "test-jwt-secret-key-at-least-32-bytes".to_owned(),
        ),
        (
            "PROVISIONING_SERVICE_TOKEN".to_owned(),
            PROV_TOKEN.to_owned(),
        ),
        (
            "SSO_ACCOUNTS_ORIGIN".to_owned(),
            "http://localhost:5180".to_owned(),
        ),
        (
            "SSO_APPS".to_owned(),
            "account=http://localhost:5180/oauth/callback".to_owned(),
        ),
    ]);
    Ok(IdentityConfig::from_map(&map)?)
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<&Value>,
    headers: &[(&str, &str)],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut b = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let req = match body {
        Some(v) => b
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))?,
        None => b.body(Body::empty())?,
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, json))
}

#[sqlx::test(migrations = "./migrations")]
async fn profile_names_expose_only_the_name_fields(pool: PgPool) -> TestResult {
    let uid = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, username, is_active) VALUES ($1, 'u.name', true)")
        .bind(uid)
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email, phone, marital_status) VALUES ($1, 'Ahmad Fauzi', '3204010101900004', 'MALE', 'Bandung', '1990-05-10', 'a@b.test', '08123456789', 'MARRIED')")
        .bind(uid)
        .execute(&pool)
        .await?;
    let state = IdentityState::from_config(pool, base_cfg()?, reqwest::Client::new());
    let app = profiles::router().with_state(state);
    let body = json!({ "userIds": [uid, uid, Uuid::new_v4()] });

    let (status, reply) = send_json(
        &app,
        Method::POST,
        "/profiles/names",
        Some(&body),
        &[("x-provisioning-token", PROV_TOKEN)],
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        reply["data"],
        json!([{
            "userId": uid,
            "username": "u.name",
            "name": "Ahmad Fauzi",
            "isActive": true,
            "avatarStorageKey": null
        }])
    );

    let (anonymous, _) = send_json(&app, Method::POST, "/profiles/names", Some(&body), &[]).await?;
    assert_eq!(anonymous, StatusCode::UNAUTHORIZED);
    Ok(())
}
