mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "./migrations")]
async fn a_request_holds_five_hundred_ids_at_most(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    for uri in [
        "/academic-years/by-ids",
        "/classrooms/by-ids",
        "/educations/by-ids",
        "/grades/by-ids",
        "/schedules/by-ids",
        "/semesters/by-ids",
        "/subjects/by-ids",
        "/teaching-assignments/by-ids",
    ] {
        for (count, expected) in [(500, StatusCode::OK), (501, StatusCode::BAD_REQUEST)] {
            let body = json!({ "ids": vec![Uuid::new_v4(); count] });
            let (status, _) = app.internal(Method::POST, uri, Some(body)).await?;
            assert_eq!(status, expected, "{uri} with {count} ids");
        }
    }
    Ok(())
}
