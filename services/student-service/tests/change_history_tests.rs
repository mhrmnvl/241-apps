mod common;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::{MockIdentityPort, RecordedAuditLog, TestResult, build_single_server_state};
use sqlx::PgPool;
use student_service::app::build_router;
use tower::ServiceExt;
use uuid::Uuid;

#[sqlx::test(migrations = "./migrations")]
async fn a_deleted_parent_is_written_to_the_history(pool: PgPool) -> TestResult {
    let parent: Uuid = sqlx::query_scalar(
        "INSERT INTO parents (name, nik, birth_place, birth_date, occupation_id)
         VALUES ('Ibu Contoh', '3204010101800001', 'Bandung', '1980-01-01', gen_random_uuid())
         RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let user_id = Uuid::new_v4();
    let identity = MockIdentityPort::new().with_user("admin", user_id, &["parents.delete"]);
    let audit_log = RecordedAuditLog::shared();
    let mut state = build_single_server_state(pool, "http://127.0.0.1:1", Arc::new(identity))?;
    state.audit_log = audit_log.clone();

    let request = Request::builder()
        .method(Method::DELETE)
        .uri(format!("/parents/{parent}"))
        .header("authorization", "Bearer admin")
        .body(Body::empty())?;
    let response = build_router(state).oneshot(request).await?;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let entries = audit_log.entries()?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "parents.delete");
    assert_eq!(entries[0].resource_id, Some(parent.to_string()));
    assert_eq!(entries[0].user_id, Some(user_id.to_string()));
    Ok(())
}
