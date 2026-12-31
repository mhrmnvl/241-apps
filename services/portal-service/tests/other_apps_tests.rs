use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use portal_service::app::build_router;
use portal_service::config::PortalConfig;
use portal_service::state::PortalState;
use serde_json::{Value, json};
use tower::ServiceExt;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestError = Box<dyn std::error::Error>;
type TestResult = Result<(), TestError>;

const ADMISSION: &str = "/portal/public/admission";
const LIBRARY: &str = "/portal/public/library-titles";
const DOWNLOAD_ID: &str = "7d1f3a52-7a0c-4a86-9f0e-0c6f1a2b3c4d";

async fn portal(apps: &[(&'static str, String)]) -> Result<Router, TestError> {
    let mut env = HashMap::from([
        ("DATABASE_URL", std::env::var("DATABASE_URL")?),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:4100".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN", "prov-tok".repeat(4)),
        ("S3_ENDPOINT", "http://127.0.0.1:9000".to_owned()),
        ("S3_BUCKET", "portal-bucket".to_owned()),
        ("S3_ACCESS_KEY_ID", "ak-test".to_owned()),
        ("S3_SECRET_ACCESS_KEY", "sk-test".to_owned()),
        ("SCHOOL_SNAPSHOT_CACHE_TTL", "0s".to_owned()),
    ]);
    env.extend(apps.iter().cloned());
    let cfg = PortalConfig::from_env_with(|key| env.get(key).cloned())?;
    Ok(build_router(PortalState::from_config(cfg).await?))
}

async fn read(app: &Router, uri: &str) -> Result<Value, TestError> {
    let request = Request::get(uri).body(Body::empty())?;
    let answer = app.clone().oneshot(request).await?;
    assert_eq!(answer.status(), StatusCode::OK, "{uri}");
    let body: Value = serde_json::from_slice(&to_bytes(answer.into_body(), 64 * 1024).await?)?;
    Ok(body["data"].clone())
}

async fn reply(server: &MockServer, route: &str, answer: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path(route))
        .and(header("x-provisioning-token", "prov-tok".repeat(4)))
        .respond_with(answer)
        .mount(server)
        .await;
}

fn with_data(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": data }))
}

async fn answer_admission(server: &MockServer) {
    let landing = json!({
        "hero": { "eyebrow": "PPDB" }, "stories": { "items": [{ "name": "Nama alumni" }] },
        "steps": { "title": "T", "description": "D", "items": [
            { "title": "Buat akun", "description": "Daftar dengan email." }] },
        "faq": { "title": "T", "description": "D", "items": [
            { "question": "Berkas apa?", "answer": "Lihat syarat." }] },
        "defaultSections": ["steps"],
    });
    let waves = json!({
        "waves": [{
            "id": DOWNLOAD_ID, "code": "G1", "name": "Gelombang 1", "academicYear": "2027/2028",
            "startDate": "2027-01-01T00:00:00Z", "endDate": "2027-03-31T00:00:00Z",
            "quota": 100, "remainingQuota": 40, "registrationFee": 150_000,
            "description": "Catatan panitia",
        }],
        "documentTypes": [{
            "id": DOWNLOAD_ID, "code": "KK", "name": "Kartu keluarga", "isRequired": true,
            "requirement": "REQUIRED", "lateDueMonths": null, "sortOrder": 1, "isActive": true,
        }],
    });
    let downloads = json!([{
        "id": DOWNLOAD_ID, "title": "Brosur", "description": "Panduan",
        "fileName": "brosur.pdf", "sizeBytes": 1024,
    }]);
    reply(server, "/admissions/landing", with_data(&landing)).await;
    reply(server, "/admissions/waves/active", with_data(&waves)).await;
    reply(
        server,
        "/admissions/downloads/active",
        with_data(&downloads),
    )
    .await;
}

fn admission_on_the_site() -> Value {
    json!({
        "steps": [{ "title": "Buat akun", "description": "Daftar dengan email." }],
        "questions": [{ "question": "Berkas apa?", "answer": "Lihat syarat." }],
        "waves": [{
            "name": "Gelombang 1", "academicYear": "2027/2028",
            "startDate": "2027-01-01T00:00:00Z", "endDate": "2027-03-31T00:00:00Z",
            "remainingQuota": 40, "registrationFee": 150_000,
        }],
        "documents": [{ "name": "Kartu keluarga", "requirement": "REQUIRED" }],
        "downloads": [{
            "id": DOWNLOAD_ID, "title": "Brosur", "description": "Panduan", "sizeBytes": 1024,
        }],
    })
}

fn nothing_known() -> Value {
    json!({ "steps": [], "questions": [], "waves": null, "documents": [], "downloads": [] })
}

#[tokio::test]
async fn the_site_reads_admission_and_keeps_the_last_answer_during_an_outage() -> TestResult {
    let server = MockServer::start().await;
    answer_admission(&server).await;
    let app = portal(&[("ADMISSION_SERVICE_URL", server.uri())]).await?;
    assert_eq!(read(&app, ADMISSION).await?, admission_on_the_site());

    server.reset().await;
    assert_eq!(read(&app, ADMISSION).await?, admission_on_the_site());
    let started_during_the_outage = portal(&[("ADMISSION_SERVICE_URL", server.uri())]).await?;
    let answer = read(&started_during_the_outage, ADMISSION).await?;
    assert_eq!(answer, nothing_known());
    Ok(())
}

#[tokio::test]
async fn one_part_of_admission_that_fails_leaves_the_others_on_the_site() -> TestResult {
    let server = MockServer::start().await;
    let nothing_open = json!({ "waves": [], "documentTypes": [] });
    reply(
        &server,
        "/admissions/waves/active",
        with_data(&nothing_open),
    )
    .await;
    reply(&server, "/admissions/landing", ResponseTemplate::new(503)).await;
    let app = portal(&[("ADMISSION_SERVICE_URL", server.uri())]).await?;
    let mut expected = nothing_known();
    expected["waves"] = json!([]);
    assert_eq!(read(&app, ADMISSION).await?, expected);
    Ok(())
}

#[tokio::test]
async fn the_site_reads_the_shelf_and_keeps_the_last_answer_during_an_outage() -> TestResult {
    let server = MockServer::start().await;
    let shelf = json!([
        { "title": "Tafsir", "author": "A. Hassan", "category": "Agama", "available": true },
        { "title": "Atlas", "author": "Tim", "category": "Geografi", "available": false },
    ]);
    reply(&server, "/library/public-titles", with_data(&shelf)).await;
    let app = portal(&[("LIBRARY_SERVICE_URL", server.uri())]).await?;
    assert_eq!(read(&app, LIBRARY).await?, shelf);
    server.reset().await;
    assert_eq!(read(&app, LIBRARY).await?, shelf);
    Ok(())
}

#[tokio::test]
async fn without_the_settings_the_parts_are_empty() -> TestResult {
    let app = portal(&[]).await?;
    assert_eq!(read(&app, ADMISSION).await?, nothing_known());
    assert_eq!(read(&app, LIBRARY).await?, json!([]));
    Ok(())
}
