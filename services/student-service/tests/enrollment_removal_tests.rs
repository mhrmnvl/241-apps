mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::enrollments;
use tower::ServiceExt;
use uuid::Uuid;

use common::{MockIdentityPort, TestResult, build_single_server_state};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

fn router(pool: &PgPool) -> Outcome<Router> {
    let identity = MockIdentityPort::new()
        .with_user("admin", Uuid::new_v4(), &["enrollments.delete"])
        .with_user("reader", Uuid::new_v4(), &["enrollments.read"]);
    let state = build_single_server_state(pool.clone(), "http://127.0.0.1:9", Arc::new(identity))?;
    Ok(enrollments::router()
        .merge(enrollments::bulk_router())
        .with_state(state))
}

async fn enroll_a_class(pool: &PgPool, students: i32) -> Outcome<Vec<Uuid>> {
    let ids = sqlx::query_scalar(
        "WITH pupils AS ( \
           INSERT INTO students (user_id, nis, nisn, status) \
           SELECT gen_random_uuid(), 'N' || n, 'S' || n, 'ACTIVE' FROM generate_series(1, $1) n \
           RETURNING id) \
         INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         SELECT id, $2, $3, 'ACTIVE' FROM pupils RETURNING id",
    )
    .bind(students)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

async fn remove(app: &Router, token: &str, ids: &[Uuid]) -> Outcome<(StatusCode, Value)> {
    let request = Request::builder()
        .method("DELETE")
        .uri("/student-enrollments/bulk")
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(Body::from(json!({ "ids": ids }).to_string()))?;
    let answer = app.clone().oneshot(request).await?;
    let status = answer.status();
    let bytes = to_bytes(answer.into_body(), 1024 * 1024).await?;
    Ok((status, serde_json::from_slice(&bytes).unwrap_or_default()))
}

async fn still_enrolled(pool: &PgPool) -> Outcome<i64> {
    Ok(
        sqlx::query_scalar("SELECT COUNT(*) FROM student_enrollments WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await?,
    )
}

#[sqlx::test(migrations = "./migrations")]
async fn a_whole_class_leaves_in_one_request(pool: PgPool) -> TestResult {
    let app = router(&pool)?;
    let mut ids = enroll_a_class(&pool, 30).await?;
    let kept = ids.pop().ok_or("no enrollment")?;
    ids.push(ids[0]);

    assert_eq!(remove(&app, "reader", &ids).await?.0, StatusCode::FORBIDDEN);
    assert_eq!(still_enrolled(&pool).await?, 30);
    assert_eq!(remove(&app, "admin", &ids).await?.0, StatusCode::NO_CONTENT);
    let left: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM student_enrollments WHERE deleted_at IS NULL")
            .fetch_all(&pool)
            .await?;
    assert_eq!(left, [kept]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn one_unknown_enrollment_removes_none(pool: PgPool) -> TestResult {
    let app = router(&pool)?;
    let mut ids = enroll_a_class(&pool, 3).await?;
    ids.push(Uuid::new_v4());
    let (status, refusal) = remove(&app, "admin", &ids).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(refusal["code"], "ENROLLMENT_NOT_FOUND");
    assert_eq!(still_enrolled(&pool).await?, 3);

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (status, refusal) = remove(&app, "admin", &too_many).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(refusal["code"], "TOO_MANY_IDS");
    Ok(())
}
