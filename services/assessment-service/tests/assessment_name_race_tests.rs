mod common;
#[path = "assessment_http_tests/helpers.rs"]
#[allow(dead_code, reason = "shared helpers for assessment tests")]
mod scores;

use std::time::Duration;

use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use scores::{PlatformWorld, full_identity, make_assignment, post, setup_app};
use serde_json::json;
use sqlx::PgPool;
use tokio::task::JoinSet;
use uuid::Uuid;

const SAVES: usize = 4;

#[sqlx::test(migrations = "./migrations")]
async fn saving_the_same_name_at_the_same_time_creates_one_assessment(pool: PgPool) -> TestResult {
    let (teacher, employee, ta_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let ta = make_assignment(
        ta_id,
        employee,
        teacher,
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut world = PlatformWorld::default();
    world.assignments.insert(ta_id, ta);
    world.employee_by_user.insert(teacher, employee);
    let identity = full_identity(
        MockIdentityPort::new(),
        "teacher",
        teacher,
        &["assessment-items.create"],
    );
    let ctx = setup_app(pool.clone(), world, identity).await?;

    let mut held_writes = pool.begin().await?;
    sqlx::query("LOCK TABLE assessment_items IN SHARE MODE")
        .execute(&mut *held_writes)
        .await?;
    let mut saves = JoinSet::new();
    for number in 0..SAVES {
        let app = ctx.app.clone();
        let name = if number % 2 == 0 { "UH 1" } else { " uh 1 " };
        let body = json!({ "teachingAssignmentId": ta_id, "name": name, "type": "DAILY" });
        saves.spawn(async move {
            let request = common::json_request(
                axum::http::Method::POST,
                "/assessment-items",
                Some("teacher"),
                None,
                Some(body),
            )
            .map_err(|err| err.to_string())?;
            let Ok(answer) = tower::ServiceExt::oneshot(app, request).await;
            Ok::<_, String>(answer.status())
        });
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    held_writes.commit().await?;
    let mut created = 0;
    while let Some(status) = saves.join_next().await {
        match status?? {
            StatusCode::CREATED => created += 1,
            refused => assert_eq!(refused, StatusCode::CONFLICT),
        }
    }
    let stored: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assessment_items")
        .fetch_one(&pool)
        .await?;
    assert_eq!((created, stored), (1, 1));

    let again = json!({ "teachingAssignmentId": ta_id, "name": "UH 1", "type": "DAILY" });
    let (status, body) = post(&ctx, "/assessment-items", "teacher", again).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "ASSESSMENT_NAME_TAKEN");
    Ok(())
}
