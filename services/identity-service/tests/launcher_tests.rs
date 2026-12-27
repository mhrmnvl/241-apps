mod auth_support;

use std::collections::HashMap;

use auth_support::{seed_user, test_config};
use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::AUTHORIZATION;
use identity_service::catalog;
use identity_service::modules::{auth, sso};
use identity_service::state::IdentityState;
use jiff::{SignedDuration, Timestamp};
use jiff_sqlx::ToSqlx;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestError = Box<dyn std::error::Error>;

async fn read_as(
    pool: &PgPool,
    username: &str,
    role_codes: &[&str],
    path: &str,
) -> Result<Value, TestError> {
    let state = IdentityState::from_config(pool.clone(), test_config()?, reqwest::Client::new());
    let app = auth::router()
        .merge(sso::router())
        .with_state(state.clone());
    let (first, others) = role_codes.split_first().ok_or("no role")?;
    let user_id = seed_user(pool, username, None, first).await?;
    for code in others {
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = $2",
        )
        .bind(user_id)
        .bind(code)
        .execute(pool)
        .await?;
    }
    let session_id = Uuid::new_v4();
    let expires = (Timestamp::now() + SignedDuration::from_hours(1)).to_sqlx();
    sqlx::query("INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at) VALUES ($1, $2, 'h', $3, $3)")
        .bind(session_id).bind(user_id).bind(expires).execute(pool).await?;
    let token = state.jwt.sign_access(
        &user_id.to_string(),
        &session_id.to_string(),
        username,
        &[],
        &[],
    )?;
    let request = Request::builder()
        .uri(path)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())?;
    let body = to_bytes(app.oneshot(request).await?.into_body(), usize::MAX).await?;
    let mut answer: Value = serde_json::from_slice(&body)?;
    Ok(answer["data"].take())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_signed_in_user_gets_the_names_of_their_roles(pool: PgPool) -> Result<(), TestError> {
    catalog::sync::sync_catalog(&pool).await?;
    sqlx::query(
        "UPDATE roles SET name = 'Kepala Tata Usaha' WHERE code = 'HEAD_OF_ADMINISTRATION'",
    )
    .execute(&pool)
    .await?;

    let me = read_as(
        &pool,
        "kepala.tu",
        &["HEAD_OF_ADMINISTRATION", "EMPLOYEE"],
        "/auth/me",
    )
    .await?;

    assert_eq!(
        me["roles"],
        serde_json::json!(["EMPLOYEE", "HEAD_OF_ADMINISTRATION"])
    );
    assert_eq!(
        me["roleNames"],
        serde_json::json!(["Pegawai", "Kepala Tata Usaha"])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_app_with_a_public_front_page_opens_at_its_staff_entry(
    pool: PgPool,
) -> Result<(), TestError> {
    catalog::sync::sync_catalog(&pool).await?;

    let apps = read_as(&pool, "admin.utama", &["SUPER_ADMIN"], "/sso/apps").await?;

    let urls: HashMap<_, _> = apps
        .as_array()
        .ok_or("no list")?
        .iter()
        .map(|app| (app["key"].as_str(), app["url"].as_str()))
        .collect();
    for (key, url) in [
        ("admission", "http://localhost:5186/login/staff"),
        ("portal", "http://localhost:5187/dashboard"),
        ("library", "http://localhost:5183"),
    ] {
        assert_eq!(urls.get(&Some(key)), Some(&Some(url)), "{key}");
    }
    Ok(())
}
