mod common;

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use platform_core::provisioning::PROVISIONING_HEADER;
use serde_json::{Map, Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use student_service::openapi::build_openapi_document;
use tower::ServiceExt as _;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state};

const HTTP_METHODS: [&str; 8] = [
    "get", "post", "put", "patch", "delete", "head", "options", "trace",
];

const MANDATORY_OPERATIONS: [(&str, &str); 21] = [
    ("/health", "get"),
    ("/students", "get"),
    ("/students/by-user/{userId}", "get"),
    ("/students/directory", "get"),
    ("/students/internal/search", "get"),
    ("/students/public-summary", "get"),
    ("/students/by-ids", "post"),
    ("/students/biodata/by-ids", "post"),
    ("/students/participant-numbers/lookup", "post"),
    ("/students/participant-numbers/issue", "post"),
    ("/students/by-id/{studentId}/participant-number", "get"),
    ("/students/enroll", "post"),
    ("/students/bulk-import", "post"),
    ("/students/bulk-import/resolve", "post"),
    ("/students/export", "get"),
    ("/students/import-template", "get"),
    ("/student-enrollments/by-classroom/{classroomId}", "get"),
    ("/student-enrollments/rollover", "post"),
    ("/student-graduations/bulk", "post"),
    ("/student-promotions", "post"),
    ("/parents/count-by-occupation/{occupationId}", "get"),
];

fn count_operations(paths: &Map<String, Value>) -> usize {
    paths
        .values()
        .filter_map(Value::as_object)
        .map(|item| {
            HTTP_METHODS
                .iter()
                .filter(|verb| item.contains_key(**verb))
                .count()
        })
        .sum()
}

fn collect_schema_refs(value: &Value, refs: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(reference) = map.get("$ref").and_then(Value::as_str)
                && let Some(name) = reference.strip_prefix("#/components/schemas/")
            {
                refs.push(name.to_owned());
            }
            for child in map.values() {
                collect_schema_refs(child, refs);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_schema_refs(item, refs);
            }
        }
        _ => {}
    }
}

#[test]
fn openapi_document_contains_all_66_operations_across_53_paths_and_matches_crate_version()
-> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.title, "241 Student Service API");
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));

    let raw = serde_json::to_value(&doc)?;
    let paths = raw
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("missing paths in OpenAPI document")?;
    assert_eq!(paths.len(), 53);
    assert_eq!(count_operations(paths), 66);

    for (route_path, verb) in MANDATORY_OPERATIONS {
        let item = paths
            .get(route_path)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("missing OpenAPI path {route_path}"))?;
        assert!(
            item.contains_key(verb),
            "missing method {verb} on OpenAPI path {route_path}"
        );
    }

    let schemas = raw
        .pointer("/components/schemas")
        .and_then(Value::as_object)
        .ok_or("missing components.schemas in OpenAPI document")?;
    let registered: HashSet<&str> = schemas.keys().map(String::as_str).collect();
    let mut refs = Vec::new();
    collect_schema_refs(&raw, &mut refs);
    let missing: Vec<String> = refs
        .into_iter()
        .filter(|name| !registered.contains(name.as_str()))
        .collect();
    assert!(missing.is_empty(), "unresolved schema refs: {missing:?}");
    Ok(())
}

fn build_multipart_body(boundary: &str, filename: &str, payload: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(payload.len() + 256);
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/vnd.openxmlformats-officedocument.spreadsheetml.sheet\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(payload);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

async fn mount_timeout_mocks(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(600))
                .set_body_json(json!({ "data": null })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/grades/levels"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(350))
                .set_body_json(json!({ "data": [7, 8, 9] })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/codes"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(350))
                .set_body_json(json!({ "data": ["7A"] })),
        )
        .mount(server)
        .await;
}

async fn assert_health_and_request_id(app: &Router) -> TestResult {
    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/health").body(Body::empty())?)
        .await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().contains_key("x-request-id"));
    let body = to_bytes(resp.into_body(), 64 * 1024).await?;
    let json: Value = serde_json::from_slice(&body)?;
    assert_eq!(json["status"], "ok");
    Ok(())
}

async fn assert_json_body_limit(app: &Router, uri: &str, auth: (&str, &str)) -> TestResult {
    let oversized = vec![b'a'; 1024 * 1024 + 128];
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(uri)
                .header(CONTENT_TYPE, "application/json")
                .header(CONTENT_LENGTH, oversized.len())
                .header(auth.0, auth.1)
                .body(Body::from(oversized))?,
        )
        .await?;
    assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
    Ok(())
}

async fn assert_upload_body_limits(app: &Router) -> TestResult {
    let boundary = "----StudentUploadBoundary";
    let too_big = build_multipart_body(boundary, "big.xlsx", &vec![b'x'; 6 * 1024 * 1024 + 128]);
    let resp_too_big = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/students/bulk-import")
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .header(CONTENT_LENGTH, too_big.len())
                .header(AUTHORIZATION, "Bearer admin-token")
                .body(Body::from(too_big))?,
        )
        .await?;
    assert_eq!(resp_too_big.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let mid_payload = build_multipart_body(boundary, "mid.xlsx", &vec![b'z'; 2_500_000]);
    let resp_mid = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/students/bulk-import")
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .header(CONTENT_LENGTH, mid_payload.len())
                .header(AUTHORIZATION, "Bearer admin-token")
                .body(Body::from(mid_payload))?,
        )
        .await?;
    assert_eq!(resp_mid.status(), StatusCode::BAD_REQUEST);
    let body = to_bytes(resp_mid.into_body(), 64 * 1024).await?;
    let json: Value = serde_json::from_slice(&body)?;
    assert!(
        json["message"]
            .as_str()
            .is_some_and(|m| m.starts_with("Berkas Excel"))
    );
    Ok(())
}

async fn assert_timeout_split(app: &Router) -> TestResult {
    let bulk_payload = serde_json::to_vec(&json!({
        "students": [{ "studentId": Uuid::new_v4() }]
    }))?;
    let bulk_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/student-graduations/bulk")
                .header(CONTENT_TYPE, "application/json")
                .header(AUTHORIZATION, "Bearer admin-token")
                .body(Body::from(bulk_payload))?,
        )
        .await?;
    assert_eq!(bulk_resp.status(), StatusCode::REQUEST_TIMEOUT);
    assert!(bulk_resp.headers().contains_key("x-request-id"));

    let standard_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/students/import-template")
                .header(AUTHORIZATION, "Bearer admin-token")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(standard_resp.status(), StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn router_enforces_1_mib_json_limit_6_mib_upload_limit_and_splits_15s_vs_bulk_timeout(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    mount_timeout_mocks(&server).await;

    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin-token",
        Uuid::new_v4(),
        &[
            "students.create",
            "students.update",
            "students.read",
            "graduations.create",
        ],
    ));
    let mut state = build_single_server_state(pool, &server.uri(), identity)?;
    state.bulk_request_timeout = Duration::from_millis(200);
    let app = build_router(state);

    assert_health_and_request_id(&app).await?;
    assert_json_body_limit(
        &app,
        "/students/by-ids",
        (PROVISIONING_HEADER, PROVISIONING_TOKEN),
    )
    .await?;
    assert_json_body_limit(
        &app,
        "/students/bulk-import/resolve",
        (AUTHORIZATION.as_str(), "Bearer admin-token"),
    )
    .await?;
    assert_upload_body_limits(&app).await?;
    assert_timeout_split(&app).await?;
    Ok(())
}
