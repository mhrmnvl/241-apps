mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{any, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{
    MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state,
    sample_profile_summary,
};

const KEYS: [&str; 11] = [
    "gender",
    "gradeId",
    "gradeName",
    "id",
    "isActive",
    "name",
    "nis",
    "nisn",
    "status",
    "userId",
    "username",
];

async fn answer_everything_empty(server: &MockServer) {
    let empty = json!({ "data": [] });
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(empty))
        .mount(server)
        .await;
}

async fn build_app(
    pool: PgPool,
    server: &MockServer,
) -> Result<Router, Box<dyn std::error::Error>> {
    let grade = Uuid::new_v4();
    let mut profiles = Vec::new();
    for (number, name, active) in [(1, "Zaki", true), (2, "ahmad", true), (3, "Budi", false)] {
        let user_id = Uuid::new_v4();
        let mut profile = sample_profile_summary(user_id, name);
        profile.username = format!("user-{number}");
        profile.is_active = active;
        profiles.push(json!(profile));
        sqlx::query(
            "INSERT INTO students (user_id, nis, nisn, status, grade_id) \
             VALUES ($1, 'N' || $2, 'S' || $2, 'ACTIVE', $3)",
        )
        .bind(user_id)
        .bind(number)
        .bind(grade)
        .execute(&pool)
        .await?;
    }
    for (endpoint, data) in [
        ("/profiles/by-ids", json!(profiles)),
        (
            "/grades/by-ids",
            json!([{ "id": grade, "name": "VII", "level": 7 }]),
        ),
        ("/classrooms/by-ids", json!([])),
    ] {
        Mock::given(method("POST"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
            .mount(server)
            .await;
    }
    let identities = MockIdentityPort::new()
        .with_user("reader", Uuid::new_v4(), &["students.read"])
        .with_user("other", Uuid::new_v4(), &["employees.read"]);
    let state = build_single_server_state(pool, &server.uri(), Arc::new(identities))?;
    Ok(build_router(state))
}

async fn get(
    app: &Router,
    header: (&str, &str),
    query: &str,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::get(format!("/students/options{query}"))
        .header(header.0, header.1)
        .body(Body::empty())?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1 << 20).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

fn names(body: &Value) -> Vec<&str> {
    let rows = body["data"].as_array().map_or(&[][..], Vec::as_slice);
    rows.iter().filter_map(|row| row["name"].as_str()).collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn options_hold_only_what_a_picker_shows(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool, &server).await?;
    let reader = ("authorization", "Bearer reader");

    let (status, body) = get(&app, reader, "").await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&body), ["ahmad", "Budi", "Zaki"]);
    let row = &body["data"][0];
    let keys: BTreeSet<&str> = row
        .as_object()
        .map_or_default(|fields| fields.keys().map(String::as_str).collect());
    assert_eq!(keys, KEYS.into());
    assert_eq!(row["gradeName"], "VII");
    assert_eq!(row["gender"], "MALE");

    for (query, expected) in [
        ("?search=AHM", vec!["ahmad"]),
        ("?search=user-3", vec!["Budi"]),
        ("?search=n1", vec!["Zaki"]),
        ("?search=s2", vec!["ahmad"]),
        ("?isActive=true", vec!["ahmad", "Zaki"]),
        ("?page=2&limit=2", vec!["Zaki"]),
    ] {
        let (_, body) = get(&app, reader, query).await?;
        assert_eq!(names(&body), expected, "{query}");
    }
    let (_, body) = get(&app, reader, "?page=2&limit=2").await?;
    assert_eq!(body["meta"]["total"], 3);
    let elsewhere = format!("?gradeId={}", Uuid::new_v4());
    let (_, body) = get(&app, reader, &elsewhere).await?;
    assert_eq!(body["meta"]["total"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn options_need_the_permission_or_the_service_token(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool, &server).await?;
    for (name, value, expected) in [
        ("authorization", "Bearer reader", StatusCode::OK),
        ("authorization", "Bearer other", StatusCode::FORBIDDEN),
        ("authorization", "Bearer nobody", StatusCode::UNAUTHORIZED),
        ("x-other", "none", StatusCode::UNAUTHORIZED),
        ("x-provisioning-token", PROVISIONING_TOKEN, StatusCode::OK),
        ("x-provisioning-token", "wrong", StatusCode::UNAUTHORIZED),
    ] {
        let (status, _) = get(&app, (name, value), "").await?;
        assert_eq!(status, expected, "{name}: {value}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn every_page_together_holds_each_student_once(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    answer_everything_empty(&server).await;
    sqlx::query(
        "INSERT INTO students (user_id, nis, nisn, status) \
         SELECT gen_random_uuid(), 'N' || n, 'S' || n, 'ACTIVE' FROM generate_series(1, 450) n",
    )
    .execute(&pool)
    .await?;
    let state = build_single_server_state(pool, &server.uri(), Arc::new(MockIdentityPort::new()))?;
    let app = build_router(state);
    let service = ("x-provisioning-token", PROVISIONING_TOKEN);

    let mut rounds = Vec::new();
    for _ in 0..2 {
        let mut ids = Vec::new();
        for page in 1..=5 {
            let (_, body) = get(&app, service, &format!("?page={page}&limit=100")).await?;
            let rows = body["data"].as_array().cloned().unwrap_or_default();
            ids.extend(rows.iter().map(|row| row["id"].to_string()));
        }
        rounds.push(ids);
    }
    assert_eq!(rounds[0].iter().collect::<BTreeSet<_>>().len(), 450);
    assert_eq!(rounds[0], rounds[1]);
    for query in ["?limit=1000", "?limit=0", "?page=0"] {
        let (status, body) = get(&app, service, query).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(body["code"], "INVALID_PAGINATION", "{query}");
    }
    Ok(())
}

async fn post_user_ids(
    app: &Router,
    token: &str,
    user_ids: &[Uuid],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::post("/students/by-user-ids")
        .header("x-provisioning-token", token)
        .header("content-type", "application/json")
        .body(Body::from(json!({ "userIds": user_ids }).to_string()))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1 << 20).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

#[sqlx::test(migrations = "./migrations")]
async fn accounts_find_their_students_in_one_request(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server).await?;
    sqlx::query("UPDATE students SET status = 'GRADUATED' WHERE nis = 'N1'")
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE students SET deleted_at = now() WHERE nis = 'N2'")
        .execute(&pool)
        .await?;
    let mut asked: Vec<Uuid> = sqlx::query_scalar("SELECT user_id FROM students")
        .fetch_all(&pool)
        .await?;
    asked.push(Uuid::new_v4());

    let (status, body) = post_user_ids(&app, PROVISIONING_TOKEN, &asked).await?;
    assert_eq!(status, StatusCode::OK);
    let mut found = names(&body);
    found.sort_unstable();
    assert_eq!(found, ["Budi", "Zaki"]);
    let rows = body["data"].as_array().ok_or("no rows")?;
    assert!(rows.iter().any(|row| row["status"] == "GRADUATED"));
    assert!(rows.iter().all(|row| row["gradeName"] == "VII"));

    let (status, _) = post_user_ids(&app, "wrong", &asked).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = post_user_ids(&app, PROVISIONING_TOKEN, &[Uuid::new_v4(); 500]).await?;
    assert_eq!(status, StatusCode::OK);
    let too_many = vec![Uuid::new_v4(); 501];
    let (status, body) = post_user_ids(&app, PROVISIONING_TOKEN, &too_many).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "TOO_MANY_IDS");
    Ok(())
}
