mod common;

use std::io::Cursor;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{Request, StatusCode};
use calamine::{Reader, Xlsx};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

use common::{MockIdentityPort, TestResult, build_single_server_state};

async fn get(app: &Router, uri: &str) -> Result<(StatusCode, Bytes), Box<dyn std::error::Error>> {
    let request = Request::get(uri)
        .header("authorization", "Bearer reader")
        .body(Body::empty())?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    Ok((status, to_bytes(response.into_body(), 1 << 20).await?))
}

#[sqlx::test(migrations = "./migrations")]
async fn the_grade_filter_limits_the_list_and_the_export(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    let (seventh, eighth) = (Uuid::new_v4(), Uuid::new_v4());
    for (nis, grade) in [("701", seventh), ("702", seventh), ("801", eighth)] {
        sqlx::query(
            "INSERT INTO students (user_id, nis, nisn, status, grade_id) \
             VALUES (gen_random_uuid(), $1, $1, 'ACTIVE', $2)",
        )
        .bind(nis)
        .bind(grade)
        .execute(&pool)
        .await?;
    }
    let identity = MockIdentityPort::new().with_user(
        "reader",
        Uuid::new_v4(),
        &["students.read", "students.read-personal"],
    );
    let app = build_router(build_single_server_state(
        pool,
        &server.uri(),
        Arc::new(identity),
    )?);

    for (query, expected) in [
        (String::new(), 3),
        (format!("?gradeId={seventh}"), 2),
        (format!("?gradeId={eighth}"), 1),
        (format!("?gradeId={}", Uuid::new_v4()), 0),
    ] {
        let (status, bytes) = get(&app, &format!("/students{query}")).await?;
        assert_eq!(status, StatusCode::OK, "{query}");
        let body: Value = serde_json::from_slice(&bytes)?;
        assert_eq!(body["meta"]["total"], expected, "{query}");

        let (status, bytes) = get(&app, &format!("/students/export{query}")).await?;
        assert_eq!(status, StatusCode::OK, "{query}");
        let mut workbook: Xlsx<_> = Xlsx::new(Cursor::new(bytes))?;
        let rows = workbook.worksheet_range("Data Siswa")?.rows().count();
        assert_eq!(rows, expected + 1, "{query}");
    }
    for path in ["/students", "/students/export"] {
        let (status, bytes) = get(&app, &format!("{path}?gradeId=seven")).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        let body: Value = serde_json::from_slice(&bytes)?;
        assert_eq!(body["code"], "INVALID_FILTER", "{path}");
    }
    Ok(())
}
