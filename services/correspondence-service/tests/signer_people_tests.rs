use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use correspondence_service::app::build_router;
use correspondence_service::clients::academic_lookup::HttpAcademicLookup;
use correspondence_service::clients::employee_lookup::HttpEmployeeLookup;
use correspondence_service::clients::identity_lookup::HttpIdentityLookup;
use correspondence_service::clients::student_lookup::HttpStudentLookup;
use correspondence_service::state::CorrespondenceState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "prov-123";
const TIMEOUT: Duration = Duration::from_secs(3);
const SIGNERS: &str = "/correspondence/signers";
const LETTERS: &str = "/correspondence/outgoing-letters";

struct EmptyStorage;

#[async_trait]
impl ObjectStoragePort for EmptyStorage {
    async fn put(&self, _: &str, _: Vec<u8>, _: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, _: &str) -> Result<(), AppError> {
        Ok(())
    }
}

fn build_app(pool: PgPool, uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), TOKEN.to_owned(), TIMEOUT);
    let address = Some(uri.to_owned());
    let ttl = Duration::ZERO;
    Ok(build_router(CorrespondenceState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: TOKEN.to_owned(),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            uri,
            TOKEN.to_owned(),
            IdentityCacheConfig {
                ttl,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            uri,
            TOKEN.to_owned(),
            TIMEOUT,
        )),
        storage: Arc::new(EmptyStorage),
        identity_lookup: Arc::new(HttpIdentityLookup::new(client.clone(), uri.to_owned(), ttl)),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            address.clone(),
            ttl,
        )),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            client.clone(),
            address.clone(),
            ttl,
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(client, address, ttl)),
    }))
}

async fn send(
    app: &Router,
    verb: Method,
    uri: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(verb)
        .uri(uri)
        .header("authorization", "Bearer staff")
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
    Ok((
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    ))
}

async fn mount(server: &MockServer, verb: &str, address: &str, data: Value) {
    Mock::given(method(verb))
        .and(path(address))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .mount(server)
        .await;
}

async fn mount_school(server: &MockServer, user_id: Uuid) {
    mount(
        server,
        "POST",
        "/auth/introspect",
        json!({
            "active": true, "userId": Uuid::new_v4(), "username": "tu", "sessionId": "s",
            "roles": [], "permissions": [
                "correspondence-settings.read", "correspondence-letters.read",
                "correspondence-letters.create", "correspondence-letters.issue"
            ]
        }),
    )
    .await;
    mount(
        server,
        "GET",
        "/school-units/profile",
        json!({ "name": "MTs Persis 241", "address": "Jl. Satu, Garut" }),
    )
    .await;
    mount(
        server,
        "POST",
        "/profiles/by-ids",
        json!([{ "userId": user_id, "name": "Nama Sekarang" }]),
    )
    .await;
}

async fn insert_signer(
    pool: &PgPool,
    employee_id: Option<Uuid>,
    name: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO correspondence_signers (employee_id, name, title, nip)
         VALUES ($1, $2, 'Ketua Panitia', 'NIP-LAMA') RETURNING id",
    )
    .bind(employee_id)
    .bind(name)
    .fetch_one(pool)
    .await
}

async fn new_letter(pool: &PgPool, signer_id: Uuid) -> Result<Value, sqlx::Error> {
    let category_id: Uuid =
        sqlx::query_scalar("SELECT id FROM letter_categories WHERE code = 'SPem' LIMIT 1")
            .fetch_one(pool)
            .await?;
    Ok(json!({
        "categoryId": category_id, "letterDate": "2026-11-19", "subject": "Undangan",
        "signerId": signer_id, "issueImmediately": true
    }))
}

#[sqlx::test(migrations = "./migrations")]
async fn a_signer_shows_the_name_and_nip_of_the_employee(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (user_id, employee_id) = (Uuid::new_v4(), Uuid::new_v4());
    mount_school(&server, user_id).await;
    mount(
        &server,
        "GET",
        "/employees/directory",
        json!([{ "id": employee_id, "userId": user_id, "nip": "NIP-BARU", "positions": ["Guru"] }]),
    )
    .await;
    let signer_id = insert_signer(&pool, Some(employee_id), "Nama Lama").await?;
    insert_signer(&pool, None, "Tamu").await?;
    let app = build_app(pool.clone(), &server.uri())?;

    let (status, body) = send(&app, Method::GET, SIGNERS, None).await?;
    assert_eq!(status, StatusCode::OK);
    let rows = body["data"].as_array().ok_or("signers missing")?;
    let shown = |name: &str| rows.iter().find(|row| row["name"] == name);
    let linked = shown("Nama Sekarang").ok_or("linked signer missing")?;
    assert_eq!(linked["nip"], "NIP-BARU");
    assert_eq!(linked["title"], "Ketua Panitia");
    let typed = shown("Tamu").ok_or("typed signer missing")?;
    assert_eq!(typed["nip"], "NIP-LAMA");

    let letter = new_letter(&pool, signer_id).await?;
    let (status, issued) = send(&app, Method::POST, LETTERS, Some(letter)).await?;
    assert_eq!(status, StatusCode::CREATED, "{issued}");
    let snapshot = &issued["data"]["signerSnapshot"];
    assert_eq!(snapshot["name"], "Nama Sekarang");
    assert_eq!(snapshot["nip"], "NIP-BARU");
    assert_eq!(snapshot["title"], "Ketua Panitia");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_letter_is_not_issued_with_an_old_name_while_employee_is_away(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    mount_school(&server, Uuid::new_v4()).await;
    let signer_id = insert_signer(&pool, Some(Uuid::new_v4()), "Nama Lama").await?;
    let app = build_app(pool.clone(), &server.uri())?;

    let letter = new_letter(&pool, signer_id).await?;
    let (status, body) = send(&app, Method::POST, LETTERS, Some(letter)).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    let letters: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM outgoing_letters")
        .fetch_one(&pool)
        .await?;
    assert_eq!(letters, 0);
    Ok(())
}
