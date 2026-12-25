mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{any, method, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{MockIdentityPort, TestResult, build_single_server_state};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

async fn start(pool: &PgPool) -> Outcome<(MockServer, Router)> {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/occupations/.*/summary$"))
        .respond_with(answer(
            &json!({ "id": Uuid::new_v4(), "name": "Guru", "isActive": true }),
        ))
        .mount(&server)
        .await;
    Mock::given(any())
        .respond_with(answer(&json!([])))
        .mount(&server)
        .await;
    let identity = MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &[
            "parents.create",
            "parents.update",
            "students.update",
            "students.read-personal",
        ],
    );
    let state = build_single_server_state(pool.clone(), &server.uri(), Arc::new(identity))?;
    Ok((server, build_router(state)))
}

fn answer(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": data }))
}

async fn send(app: &Router, verb: &str, uri: &str, body: &Value) -> Outcome<(StatusCode, Value)> {
    let request = Request::builder()
        .method(verb)
        .uri(uri)
        .header("authorization", "Bearer admin")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

async fn old_parent(pool: &PgPool) -> Outcome<Uuid> {
    Ok(sqlx::query_scalar(
        "INSERT INTO parents (name, nik, birth_place, birth_date, email, phone, occupation_id) \
         VALUES ('Budi', 'ABC', 'Bandung', '1970-01-01', 'budi@', '022-5940123', gen_random_uuid()) \
         RETURNING id",
    )
    .fetch_one(pool)
    .await?)
}

async fn contact(pool: &PgPool, id: Uuid) -> Outcome<(String, String, Option<String>)> {
    Ok(
        sqlx::query_as("SELECT name, nik, phone FROM parents WHERE id = $1")
            .bind(id)
            .fetch_one(pool)
            .await?,
    )
}

#[sqlx::test(migrations = "./migrations")]
async fn an_old_invalid_number_does_not_block_another_change(pool: PgPool) -> TestResult {
    let (_server, app) = start(&pool).await?;
    let parent = old_parent(&pool).await?;
    let uri = format!("/parents/{parent}");
    let form = json!({
        "name": "Budi Santoso", "nik": "ABC", "email": "budi@", "phone": "022-5940123"
    });

    let (status, body) = send(&app, "PATCH", &uri, &form).await?;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        contact(&pool, parent).await?,
        (
            "Budi Santoso".to_owned(),
            "ABC".to_owned(),
            Some("022-5940123".to_owned())
        )
    );
    for (change, code) in [
        (json!({ "nik": "ABD" }), "NIK_INVALID"),
        (json!({ "phone": "0221234567" }), "PHONE_INVALID"),
        (json!({ "email": "budi" }), "EMAIL_INVALID"),
    ] {
        let (status, body) = send(&app, "PATCH", &uri, &change).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{change}");
        assert_eq!(body["code"], code);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_parent_follows_the_rules_and_the_phone_is_stored_one_way(
    pool: PgPool,
) -> TestResult {
    let (_server, app) = start(&pool).await?;
    let mut form = json!({
        "name": "Budi", "nik": "ABC", "birthPlace": "Bandung", "birthDate": "1970-01-01",
        "phone": "+62 812-3456-7890", "email": " Budi@Contoh.ID ", "occupationId": Uuid::new_v4()
    });

    let (status, body) = send(&app, "POST", "/parents", &form).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "NIK_INVALID");
    assert_eq!(body["data"]["field"], "nik");

    form["nik"] = json!("3204010101700001");
    let (status, body) = send(&app, "POST", "/parents", &form).await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["personal"]["phone"], "081234567890");
    assert_eq!(body["data"]["personal"]["email"], "budi@contoh.id");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_old_invalid_nisn_stays_until_it_is_changed(pool: PgPool) -> TestResult {
    let (_server, app) = start(&pool).await?;
    let student: Uuid = sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status, previous_school_npsn) \
         VALUES (gen_random_uuid(), '2026201', '12', 'ACTIVE', 'MI-1') RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let uri = format!("/students/{student}");
    let form = json!({ "nisn": "12", "previousSchoolNpsn": "MI-1", "siblingCount": 2 });

    let (status, body) = send(&app, "PATCH", &uri, &form).await?;

    assert_eq!(status, StatusCode::OK, "{body}");
    for (change, code) in [
        (json!({ "nisn": "13" }), "NISN_INVALID"),
        (json!({ "previousSchoolNpsn": "MI-2" }), "NPSN_INVALID"),
    ] {
        let (status, body) = send(&app, "PATCH", &uri, &change).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{change}");
        assert_eq!(body["code"], code);
    }
    let (status, _) = send(&app, "PATCH", &uri, &json!({ "nisn": "" })).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}
