mod auth_support;

use auth_support::{build_auth_app, post_json, seed_user};
use axum::body::Body;
use axum::http::header::AUTHORIZATION;
use axum::http::{Request, StatusCode};
use identity_service::app::build_router;
use identity_service::catalog;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PASSPHRASE: &str = "valid passphrase";

#[sqlx::test(migrations = "./migrations")]
async fn who_received_or_lost_a_role_is_written_to_the_history(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (auth, state) = build_auth_app(pool.clone())?;
    let hash = state.password.hash(PASSPHRASE).await?;
    let admin = seed_user(&pool, "super.admin", Some(&hash), "APPLICANT").await?;
    let teacher = seed_user(&pool, "guru.budi", None, "TEACHER").await?;
    let role: Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE code = 'EMPLOYEE'")
        .fetch_one(&pool)
        .await?;
    let login = json!({ "login": "super.admin", "password": PASSPHRASE });
    let (_, _, body) = post_json(&auth, "/auth/login", &login, &[]).await?;
    let token = body["data"]["accessToken"].as_str().ok_or("no token")?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = 'SUPER_ADMIN'",
    )
    .bind(admin)
    .execute(&pool)
    .await?;
    let bearer = format!("Bearer {token}");
    let app = build_router(state);

    let (status, _, _) = post_json(
        &app,
        &format!("/roles/{role}/assign"),
        &json!({ "userId": teacher }),
        &[("authorization", &bearer)],
    )
    .await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let request = Request::delete(format!("/roles/{role}/users/{teacher}"))
        .header(AUTHORIZATION, &bearer)
        .body(Body::empty())?;
    let response = app.oneshot(request).await?;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let rows: Vec<(String, Option<Uuid>, Option<Uuid>, Value)> = sqlx::query_as(
        "SELECT action, user_id, resource_id, metadata FROM audit_logs ORDER BY created_at",
    )
    .fetch_all(&pool)
    .await?;
    let actions: Vec<&str> = rows.iter().map(|row| row.0.as_str()).collect();
    assert_eq!(actions, ["roles.assign", "roles.users.delete"]);
    for (_, user_id, resource_id, metadata) in &rows {
        assert_eq!(*user_id, Some(admin));
        assert_eq!(*resource_id, Some(role));
        assert!(metadata.to_string().contains(&teacher.to_string()));
    }
    Ok(())
}
