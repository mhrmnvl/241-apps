mod common;

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use tower::ServiceExt;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

use common::{MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state};

#[sqlx::test(migrations = "./migrations")]
async fn a_service_gets_every_student_up_to_the_limit_it_asks_for(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    sqlx::query(
        "INSERT INTO students (user_id, nis, nisn, status) \
         SELECT gen_random_uuid(), 'N' || n, 'S' || n, 'ACTIVE' FROM generate_series(1, 450) n",
    )
    .execute(&pool)
    .await?;
    let state = build_single_server_state(pool, &server.uri(), Arc::new(MockIdentityPort::new()))?;
    let app = build_router(state);

    for (query, expected) in [("", 50), ("?limit=1", 1), ("?limit=1000", 450)] {
        let uri = format!("/students/internal/search{query}");
        let request = Request::get(&uri)
            .header("x-provisioning-token", PROVISIONING_TOKEN)
            .body(Body::empty())?;
        let response = app.clone().oneshot(request).await?;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), 1 << 20).await?)?;
        assert_eq!(
            body["data"].as_array().map(Vec::len),
            Some(expected),
            "{uri}"
        );
    }
    for limit in ["1001", "0", "many"] {
        let request = Request::get(format!("/students/internal/search?limit={limit}"))
            .header("x-provisioning-token", PROVISIONING_TOKEN)
            .body(Body::empty())?;
        let status = app.clone().oneshot(request).await?.status();
        assert_eq!(status, StatusCode::BAD_REQUEST, "{limit}");
    }
    Ok(())
}
