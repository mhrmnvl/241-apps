mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn every_change_is_written_to_the_history(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    let user_id = app
        .identity
        .grant("admin", &["time-slots.create", "time-slots.update"])
        .await;

    let body = json!({ "code": "LESSON", "name": "KBM" });
    let (status, created) = app
        .bearer(Method::POST, "/time-slots/types", "admin", Some(body))
        .await?;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().unwrap_or_default();
    let uri = format!("/time-slots/types/{id}");
    let (status, _) = app
        .bearer(
            Method::PATCH,
            &uri,
            "admin",
            Some(json!({ "name": "Belajar" })),
        )
        .await?;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = app.bearer(Method::DELETE, &uri, "admin", None).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let entries = app.audit_log.entries()?;
    let actions: Vec<&str> = entries.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(
        actions,
        ["time-slots.types.create", "time-slots.types.update"]
    );
    for entry in &entries {
        assert_eq!(entry.resource, "time-slots/types");
        assert_eq!(entry.resource_id.as_deref(), Some(id));
        assert_eq!(entry.user_id, Some(user_id.to_string()));
    }
    Ok(())
}
