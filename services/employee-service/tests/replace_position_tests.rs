mod common;

use axum::Router;
use axum::http::{Method, StatusCode};
use common::{TestResult, build_app, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

struct Office {
    app: Router,
    pool: PgPool,
    uri: String,
}

async fn employee(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO employees (user_id, employment_type_id)
         SELECT gen_random_uuid(), id FROM employment_types WHERE code = 'PNS' RETURNING id",
    )
    .fetch_one(pool)
    .await
}

async fn position(pool: &PgPool, name: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM positions WHERE name = $1")
        .bind(name)
        .fetch_one(pool)
        .await
}

async fn office(pool: PgPool, server: &MockServer) -> Result<Office, Box<dyn std::error::Error>> {
    for (token, permissions) in [
        ("full", vec!["employees.create", "employees.delete"]),
        ("add-only", vec!["employees.create"]),
    ] {
        Mock::given(method("POST"))
            .and(path("/auth/introspect"))
            .and(body_partial_json(json!({ "token": token })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {
                "active": true, "userId": Uuid::new_v4(), "username": token,
                "sessionId": token, "roles": [], "permissions": permissions
            } })))
            .mount(server)
            .await;
    }
    let uri = format!("/employee-positions?employeeId={}", employee(&pool).await?);
    Ok(Office {
        app: build_app(pool.clone(), &server.uri())?,
        pool,
        uri,
    })
}

impl Office {
    async fn assign(
        &self,
        token: &str,
        position_id: Uuid,
        replaces_id: Option<&Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let body = json!({
            "positionId": position_id, "hireDate": "2026-01-01",
            "isPrimary": true, "replacesId": replaces_id
        });
        send_json(&self.app, token, Method::POST, &self.uri, Some(body)).await
    }

    async fn held(&self) -> Result<Vec<(String, bool)>, sqlx::Error> {
        sqlx::query_as(
            "SELECT p.name, ep.is_primary FROM employee_positions ep
             JOIN positions p ON p.id = ep.position_id
             WHERE ep.deleted_at IS NULL ORDER BY p.name",
        )
        .fetch_all(&self.pool)
        .await
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_main_position_takes_the_place_of_the_old_one(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let office = office(pool.clone(), &server).await?;
    let (_, old) = office
        .assign("full", position(&pool, "Guru").await?, None)
        .await?;
    let old_id = &old["data"]["id"];

    let (status, _) = office
        .assign("full", position(&pool, "Humas").await?, Some(old_id))
        .await?;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(office.held().await?, vec![("Humas".to_owned(), true)]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_refused_replacement_leaves_the_old_main_position(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let office = office(pool.clone(), &server).await?;
    let teacher = position(&pool, "Guru").await?;
    let humas = position(&pool, "Humas").await?;
    office.assign("full", humas, None).await?;
    let (_, old) = office.assign("full", teacher, None).await?;
    let old_id = &old["data"]["id"];
    let before = office.held().await?;
    assert_eq!(
        before,
        vec![("Guru".to_owned(), true), ("Humas".to_owned(), false)]
    );

    let laboran = position(&pool, "Laboran").await?;
    let unknown = json!(Uuid::new_v4());
    for (token, target, replaces, expected) in [
        ("full", humas, old_id, StatusCode::CONFLICT),
        ("full", Uuid::new_v4(), old_id, StatusCode::NOT_FOUND),
        ("full", laboran, &unknown, StatusCode::NOT_FOUND),
        ("add-only", laboran, old_id, StatusCode::FORBIDDEN),
    ] {
        let (status, body) = office.assign(token, target, Some(replaces)).await?;
        assert_eq!(status, expected, "{body}");
        assert_eq!(office.held().await?, before, "{body}");
    }
    Ok(())
}
