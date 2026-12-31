mod common;

use axum::Router;
use axum::http::{Method, StatusCode};
use common::{TestResult, build_app, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn mount_identity(server: &MockServer, uid: Uuid) -> TestResult {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": Uuid::new_v4().to_string(),
                "username": "employee-tester@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": ["employees.create"]
            }
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": false, "nikOwnerId": null }
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": { "id": uid.to_string() }
        })))
        .mount(server)
        .await;
    Ok(())
}

async fn seeded_employment_type(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM employment_types WHERE code = 'PNS'")
        .fetch_one(pool)
        .await
}

async fn seed_employee_user(pool: &PgPool, uid: Uuid, et_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO employees (user_id, employment_type_id) VALUES ($1, $2)")
        .bind(uid)
        .bind(et_id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn post_employee(
    app: &Router,
    et_id: Uuid,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(
        app,
        "tok",
        Method::POST,
        "/employees",
        Some(json!({
            "name": "Collide User",
            "nik": "3201011505800020",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01",
            "employmentTypeId": et_id
        })),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn employee_insert_failure_takes_back_account(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let uid = Uuid::new_v4();
    let et_id = seeded_employment_type(&pool).await?;
    seed_employee_user(&pool, uid, et_id).await?;
    mount_identity(&server, uid).await?;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{uid}/take-back")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let app = build_app(pool, &server.uri())?;
    let (status, body) = post_employee(&app, et_id).await?;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    server.verify().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employee_take_back_failure_falls_back_to_deprovision(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let uid = Uuid::new_v4();
    let et_id = seeded_employment_type(&pool).await?;
    seed_employee_user(&pool, uid, et_id).await?;
    mount_identity(&server, uid).await?;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{uid}/take-back")))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{uid}")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let app = build_app(pool, &server.uri())?;
    let (status, body) = post_employee(&app, et_id).await?;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    server.verify().await;
    Ok(())
}
