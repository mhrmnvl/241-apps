use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use counseling_service::app::build_router;
use counseling_service::clients::academic_lookup::HttpAcademicLookup;
use counseling_service::clients::employee_lookup::HttpEmployeeLookup;
use counseling_service::clients::profile_lookup::HttpProfileLookup;
use counseling_service::clients::student_lookup::HttpStudentLookup;
use counseling_service::state::CounselingState;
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
const SIGNERS: &str = "/counseling-signers";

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
    let ttl = Duration::ZERO;
    Ok(build_router(CounselingState {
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
        student_lookup: Arc::new(HttpStudentLookup::new(client.clone(), uri.to_owned())),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), uri.to_owned())),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(client.clone(), uri.to_owned())),
        profile_lookup: Arc::new(HttpProfileLookup::new(client, uri.to_owned(), ttl)),
    }))
}

async fn send(
    app: &Router,
    verb: Method,
    uri: &str,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(verb)
        .uri(uri)
        .header("authorization", "Bearer staff")
        .body(Body::empty())?;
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
                "counseling-letters.read", "counseling-letters.issue", "counseling-letters.settings"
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
        "/profiles/names",
        json!([{ "userId": user_id, "username": "user", "isActive": true, "name": "Nama Sekarang" }]),
    )
    .await;
}

async fn insert_signer(
    pool: &PgPool,
    employee_id: Option<Uuid>,
    name: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO counseling_signers (employee_id, name, title, nip, role_slot)
         VALUES ($1, $2, 'Ketua Panitia', 'NIP-LAMA', 'OTHER') RETURNING id",
    )
    .bind(employee_id)
    .bind(name)
    .fetch_one(pool)
    .await
}

async fn insert_draft(pool: &PgPool, signer_id: Uuid) -> Result<String, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters (letter_type, status, letter_year, letter_date, city,
             subject, subject_kind, student_name_snapshot, body_text, details_json,
             primary_signer_id, created_by_id)
         VALUES ('WARNING_LETTER', 'DRAFT', 2026, '2026-11-19', 'Garut', 'Peringatan',
             'EXTERNAL_PERSON', 'Tamu', 'Isi surat', $1, $2, gen_random_uuid()) RETURNING id",
    )
    .bind(json!({
        "type": "WARNING_LETTER", "warningLevel": 1,
        "ethicsArticle": "Pasal 1", "ethicsDescription": "Kedisiplinan"
    }))
    .bind(signer_id)
    .fetch_one(pool)
    .await?;
    Ok(format!("/counseling-letters/{id}"))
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

    let (status, body) = send(&app, Method::GET, SIGNERS).await?;
    assert_eq!(status, StatusCode::OK);
    let rows = body["data"].as_array().ok_or("signers missing")?;
    let shown = |name: &str| rows.iter().find(|row| row["name"] == name);
    let linked = shown("Nama Sekarang").ok_or("linked signer missing")?;
    assert_eq!(linked["nip"], "NIP-BARU");
    assert_eq!(linked["title"], "Ketua Panitia");
    let typed = shown("Tamu").ok_or("typed signer missing")?;
    assert_eq!(typed["nip"], "NIP-LAMA");

    let letter = insert_draft(&pool, signer_id).await?;
    let (status, draft) = send(&app, Method::GET, &letter).await?;
    assert_eq!(status, StatusCode::OK, "{draft}");
    assert_eq!(draft["data"]["signers"][0]["name"], "Nama Sekarang");
    let (status, issued) = send(&app, Method::POST, &format!("{letter}/issue")).await?;
    assert_eq!(status, StatusCode::OK, "{issued}");
    let snapshot = &issued["data"]["signers"][0];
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

    let letter = insert_draft(&pool, signer_id).await?;
    let (status, body) = send(&app, Method::POST, &format!("{letter}/issue")).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    let issued: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM counseling_letters WHERE status = 'ISSUED'")
            .fetch_one(&pool)
            .await?;
    assert_eq!(issued, 0);
    Ok(())
}
