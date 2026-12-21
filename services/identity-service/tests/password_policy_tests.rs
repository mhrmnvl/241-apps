mod auth_support;

use auth_support::{build_auth_app, post_json, seed_user};
use axum::http::StatusCode;
use identity_service::{
    catalog,
    shared::{password::random_readable_password, sha256_hex},
};
use serde_json::json;
use sqlx::PgPool;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn readable_password_meets_minimum() {
    let password = random_readable_password();
    assert!(password.chars().count() >= 12);
    assert!(platform_core::password_policy::check_password(&password, None).is_ok());
}

#[sqlx::test(migrations = "./migrations")]
async fn change_and_reset_enforce_policy_before_writes(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, state) = build_auth_app(pool.clone())?;
    let hash = state.password.hash("CurrentSecret!").await?;
    let uid = seed_user(&pool, "budi.santoso", Some(&hash), "APPLICANT").await?;
    let (_, _, login) = post_json(
        &app,
        "/auth/login",
        &json!({"identifier":"budi.santoso", "password":"CurrentSecret!"}),
        &[],
    )
    .await?;
    let bearer = format!(
        "Bearer {}",
        login["data"]["accessToken"].as_str().ok_or("no token")?
    );
    sqlx::query("INSERT INTO password_reset_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, now() + interval '10 minutes')")
        .bind(uid).bind(sha256_hex("fixture-token")).execute(&pool).await?;
    for (password, code) in [
        ("abcdefghijk", "PASSWORD_TOO_SHORT"),
        ("PASSWORD1234", "PASSWORD_TOO_COMMON"),
        ("xxBudi.Santoso99", "PASSWORD_CONTAINS_USERNAME"),
        (&"x".repeat(129), "PASSWORD_TOO_LONG"),
    ] {
        let (status, _, body) = post_json(
            &app,
            "/auth/change-password",
            &json!({"currentPassword":"CurrentSecret!", "newPassword":password}),
            &[("authorization", &bearer)],
        )
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], code);
        let (status, _, body) = post_json(
            &app,
            "/auth/reset-password",
            &json!({"token":"fixture-token", "newPassword":password}),
            &[],
        )
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], code);
    }
    let (status, _, _) = post_json(
        &app,
        "/auth/reset-password",
        &json!({"token":"fixture-token", "newPassword":"  kuda lari "}),
        &[],
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}
