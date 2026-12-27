mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use common::{MockIdentityPort, TestResult, build_single_server_state};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use tower::ServiceExt;
use uuid::Uuid;

async fn seed(pool: &PgPool, nis: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status)
         VALUES (gen_random_uuid(), $1, 'S' || $1, 'ACTIVE') RETURNING id",
    )
    .bind(nis)
    .fetch_one(pool)
    .await
}

async fn stored(pool: &PgPool) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT id, nis FROM students ORDER BY nis")
        .fetch_all(pool)
        .await
}

fn app(pool: PgPool) -> Result<Router, Box<dyn std::error::Error>> {
    let identity = MockIdentityPort::new()
        .with_user("admin", Uuid::new_v4(), &["students.update"])
        .with_user("reader", Uuid::new_v4(), &["students.read"]);
    let state = build_single_server_state(pool, "http://127.0.0.1:1", Arc::new(identity))?;
    Ok(build_router(state))
}

async fn save(
    app: &Router,
    token: &str,
    entries: &[(Uuid, &str)],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let students: Vec<Value> = entries
        .iter()
        .map(|(id, nis)| json!({ "studentId": id, "nis": nis }))
        .collect();
    let request = Request::builder()
        .method(Method::PUT)
        .uri("/students/nis")
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(Body::from(json!({ "students": students }).to_string()))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

#[sqlx::test(migrations = "./migrations")]
async fn two_students_swap_numbers_and_an_unknown_one_is_left_out(pool: PgPool) -> TestResult {
    let first = seed(&pool, "001").await?;
    let second = seed(&pool, "002").await?;
    let unknown = Uuid::new_v4();
    let app = app(pool.clone())?;

    let entries = [(first, "002"), (second, " 001 "), (unknown, "009")];
    let (status, body) = save(&app, "admin", &entries).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let saved = body["data"].as_array().ok_or("no list")?;
    assert_eq!(saved.len(), 2);
    assert!(!saved.contains(&json!(unknown)));
    assert_eq!(
        stored(&pool).await?,
        [(second, "001".to_owned()), (first, "002".to_owned())]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_refused_list_changes_nobody(pool: PgPool) -> TestResult {
    let first = seed(&pool, "001").await?;
    let second = seed(&pool, "002").await?;
    seed(&pool, "003").await?;
    let before = stored(&pool).await?;
    let app = app(pool.clone())?;

    let held_by_another = [(first, "004"), (second, "003")];
    let same_twice = [(first, "005"), (second, "005")];
    for entries in [&held_by_another, &same_twice] {
        let (status, body) = save(&app, "admin", entries).await?;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["code"], "STUDENT_NIS_EXISTS");
    }
    let (status, _) = save(&app, "admin", &[(first, "  ")]).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = save(&app, "reader", &[(first, "006")]).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(stored(&pool).await?, before);
    Ok(())
}
