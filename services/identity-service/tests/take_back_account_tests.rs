use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request, StatusCode};
use identity_service::catalog;
use identity_service::config::IdentityConfig;
use identity_service::modules::accounts;
use identity_service::state::IdentityState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "test-provisioning-token-32-chars!!";
const NIK: &str = "3204010101800099";

async fn start(pool: &PgPool) -> Outcome<Router> {
    catalog::sync::sync_catalog(pool).await?;
    let settings = HashMap::from(
        [
            (
                "DATABASE_URL",
                "postgresql://mts241:mts241@127.0.0.1:5433/postgres",
            ),
            ("NODE_ENV", "development"),
            ("JWT_SECRET", "test-jwt-secret-key-at-least-32-bytes"),
            ("PROVISIONING_SERVICE_TOKEN", PROV_TOKEN),
            ("SSO_ACCOUNTS_ORIGIN", "http://localhost:5180"),
            ("SSO_APPS", "account=http://localhost:5180/oauth/callback"),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned())),
    );
    let config = IdentityConfig::from_map(&settings)?;
    let state = IdentityState::from_config(pool.clone(), config, reqwest::Client::new());
    Ok(accounts::router().with_state(state))
}

async fn send(app: &Router, method: Method, uri: &str) -> Outcome<StatusCode> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-provisioning-token", PROV_TOKEN)
        .body(Body::empty())?;
    Ok(app.clone().oneshot(request).await?.status())
}

async fn send_unauthorized(app: &Router, method: Method, uri: &str) -> Outcome<StatusCode> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())?;
    Ok(app.clone().oneshot(request).await?.status())
}

async fn provision_fresh_account(pool: &PgPool, username: &str, nik: &str) -> Outcome<Uuid> {
    let app = start(pool).await?;
    let body = json!({
        "username": username,
        "passwordHash": "$2b$04$abcdefghijklmnopqrstuuKq0a0z0z0z0z0z0z0z0z0z0z0z0z0z0",
        "roleCode": "STUDENT",
        "profile": {
            "name": "Budi Santoso", "nik": nik, "gender": "MALE",
            "birthPlace": "Bandung", "birthDate": "2010-01-01"
        }
    });
    let request = Request::builder()
        .method(Method::POST)
        .uri("/accounts")
        .header("x-provisioning-token", PROV_TOKEN)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))?;
    let resp = app.clone().oneshot(request).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let raw = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&raw)?;
    Ok(parsed["data"]["id"]
        .as_str()
        .ok_or("no id")?
        .parse::<Uuid>()?)
}

#[sqlx::test(migrations = "./migrations")]
async fn take_back_removes_unused_fresh_account_and_frees_username_and_nik(
    pool: PgPool,
) -> TestResult {
    let app = start(&pool).await?;
    let uid = provision_fresh_account(&pool, "siswa.budi", NIK).await?;

    let st = send(&app, Method::DELETE, &format!("/accounts/{uid}/take-back")).await?;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE id = $1")
        .bind(uid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(user_count, 0);
    let profile_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM profiles WHERE user_id = $1")
        .bind(uid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(profile_count, 0);
    let role_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_roles WHERE user_id = $1")
        .bind(uid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(role_count, 0);

    let username_taken: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM users WHERE lower(username) = lower('siswa.budi'))",
    )
    .fetch_one(&pool)
    .await?;
    assert!(!username_taken);
    let nik_taken: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM profiles WHERE nik = $1)")
            .bind(NIK)
            .fetch_one(&pool)
            .await?;
    assert!(!nik_taken);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn take_back_refuses_account_that_signed_in_and_leaves_it_unchanged(
    pool: PgPool,
) -> TestResult {
    let app = start(&pool).await?;
    let uid = provision_fresh_account(&pool, "siswa.signin", "3204010101800088").await?;
    sqlx::query("UPDATE users SET last_login_at = now() WHERE id = $1")
        .bind(uid)
        .execute(&pool)
        .await?;

    let st = send(&app, Method::DELETE, &format!("/accounts/{uid}/take-back")).await?;
    assert_eq!(st, StatusCode::CONFLICT);

    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE id = $1")
        .bind(uid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(user_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn take_back_refuses_old_account_and_leaves_it_unchanged(pool: PgPool) -> TestResult {
    let app = start(&pool).await?;
    let uid = provision_fresh_account(&pool, "siswa.old", "3204010101800077").await?;
    sqlx::query("UPDATE users SET created_at = now() - interval '2 hours' WHERE id = $1")
        .bind(uid)
        .execute(&pool)
        .await?;

    let st = send(&app, Method::DELETE, &format!("/accounts/{uid}/take-back")).await?;
    assert_eq!(st, StatusCode::CONFLICT);

    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE id = $1")
        .bind(uid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(user_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn take_back_twice_is_no_error(pool: PgPool) -> TestResult {
    let app = start(&pool).await?;
    let uid = provision_fresh_account(&pool, "siswa.twice", "3204010101800066").await?;

    let first = send(&app, Method::DELETE, &format!("/accounts/{uid}/take-back")).await?;
    assert_eq!(first, StatusCode::NO_CONTENT);
    let second = send(&app, Method::DELETE, &format!("/accounts/{uid}/take-back")).await?;
    assert_eq!(second, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn take_back_for_missing_account_is_no_error(pool: PgPool) -> TestResult {
    let app = start(&pool).await?;
    let missing = Uuid::new_v4();
    let st = send(
        &app,
        Method::DELETE,
        &format!("/accounts/{missing}/take-back"),
    )
    .await?;
    assert_eq!(st, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn take_back_without_token_is_401(pool: PgPool) -> TestResult {
    let app = start(&pool).await?;
    let uid = provision_fresh_account(&pool, "siswa.tok", "3204010101800055").await?;
    let st = send_unauthorized(&app, Method::DELETE, &format!("/accounts/{uid}/take-back")).await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    Ok(())
}
