use std::collections::{BTreeSet, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS,
    ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_REQUEST_HEADERS, ACCESS_CONTROL_REQUEST_METHOD,
    AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, ORIGIN, VARY,
};
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration as ChronoDuration, Utc};
use chrono_tz::Asia::Jakarta;
use exam_service::app::build_router;
use exam_service::jobs::{
    SingleFlight, TickOutcome, activity_lifecycle, finalize_due_sessions, join_all,
    publish_offline_scores, publish_scores, spawn_all,
};
use exam_service::openapi::{build_openapi_document, render_openapi_json};
use exam_service::platform::academic::HttpAcademicLookup;
use exam_service::platform::assessment::{HttpScorePublisher, PublishOutcome, ScorePublisherPort};
use exam_service::platform::hr::HttpHrLookup;
use exam_service::platform::identity::HttpIdentityDirectory;
use exam_service::platform::student::HttpStudentLookup;
use exam_service::platform::ttl_cache::TtlCache;
use exam_service::shared::score_payload::ExamScorePayload;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use serde_json::{Map, Value, json};
use sqlx::PgPool;
use tokio::sync::{Notify, Semaphore, watch};
use tower::ServiceExt as _;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ALLOWED_ORIGIN: &str = "https://exam.mts241.sch.id";
const SECRET: &str = "secret-at-least-thirty-two-chars!!";
const HTTP_METHODS: [&str; 8] = [
    "get", "post", "put", "patch", "delete", "head", "options", "trace",
];

const EXPECTED_OPERATIONS: [(&str, &str); 126] = [
    ("get", "/exam-activities"),
    ("post", "/exam-activities"),
    ("get", "/exam-activities/readiness"),
    ("get", "/exam-activities/{id}"),
    ("patch", "/exam-activities/{id}"),
    ("patch", "/exam-activities/{id}/auto-status"),
    ("post", "/exam-activities/{id}/classrooms"),
    ("post", "/exam-activities/{id}/package"),
    ("post", "/exam-activities/{id}/participant-numbers/issue"),
    ("patch", "/exam-activities/{id}/policy"),
    ("post", "/exam-activities/{id}/token/rotate"),
    ("get", "/exam-events"),
    ("post", "/exam-events"),
    ("get", "/exam-events/{id}"),
    ("patch", "/exam-events/{id}"),
    ("get", "/exam-events/{id}/attendance-files"),
    ("put", "/exam-events/{id}/attendance-files"),
    ("get", "/exam-events/{id}/attendance-files/{fileId}"),
    ("post", "/exam-events/{id}/credentials/reset"),
    ("get", "/exam-events/{id}/print-pack"),
    ("get", "/exam-events/{id}/rooms"),
    ("post", "/exam-events/{id}/rooms"),
    ("post", "/exam-events/{id}/seats/generate"),
    ("post", "/exam-events/{id}/supervisor-slots/generate"),
    ("post", "/exam-files"),
    ("get", "/exam-files/{id}"),
    ("get", "/exam-grading/schedules"),
    ("get", "/exam-grading/schedules/{scheduleId}/sessions"),
    (
        "get",
        "/exam-grading/schedules/{scheduleId}/sessions/details",
    ),
    ("get", "/exam-grading/sessions/{sessionId}"),
    (
        "patch",
        "/exam-grading/sessions/{sessionId}/answers/{questionId}",
    ),
    ("post", "/exam-imports"),
    ("post", "/exam-imports/preview"),
    ("get", "/exam-imports/template"),
    ("get", "/exam-offline/schedules"),
    ("post", "/exam-offline/schedules/{id}/import"),
    ("post", "/exam-offline/schedules/{id}/publish"),
    ("get", "/exam-offline/schedules/{id}/roster"),
    ("get", "/exam-offline/schedules/{id}/sheet"),
    ("put", "/exam-offline/schedules/{id}/students/{studentId}"),
    ("get", "/exam-packages"),
    ("post", "/exam-packages"),
    ("delete", "/exam-packages/{id}"),
    ("get", "/exam-packages/{id}"),
    ("patch", "/exam-packages/{id}"),
    ("post", "/exam-packages/{id}/approve"),
    ("post", "/exam-packages/{id}/copy"),
    ("post", "/exam-packages/{id}/items/{itemId}/adjust-key"),
    ("get", "/exam-packages/{id}/print"),
    ("post", "/exam-packages/{id}/questions"),
    ("put", "/exam-packages/{id}/questions/order"),
    ("post", "/exam-packages/{id}/questions/take"),
    ("delete", "/exam-packages/{id}/questions/{questionId}"),
    ("get", "/exam-packages/{id}/questions/{questionId}"),
    ("patch", "/exam-packages/{id}/questions/{questionId}"),
    ("post", "/exam-packages/{id}/return"),
    ("post", "/exam-packages/{id}/submit"),
    ("post", "/exam-participant-numbers/issue"),
    ("post", "/exam-participant-numbers/lookup"),
    ("get", "/exam-policy-presets"),
    ("patch", "/exam-policy-presets/{type}"),
    ("get", "/exam-questions/scope"),
    ("get", "/exam-rooms/field-notes"),
    ("get", "/exam-rooms/overview"),
    ("get", "/exam-rooms/reports"),
    ("patch", "/exam-rooms/{roomId}"),
    ("get", "/exam-rooms/{roomId}/access-code"),
    ("get", "/exam-rooms/{roomId}/audit-logs"),
    ("post", "/exam-rooms/{roomId}/extend-time"),
    ("get", "/exam-rooms/{roomId}/monitor"),
    ("get", "/exam-rooms/{roomId}/reports/{slotId}"),
    ("put", "/exam-rooms/{roomId}/reports/{slotId}"),
    ("post", "/exam-rooms/{roomId}/reports/{slotId}/absences"),
    ("post", "/exam-rooms/{roomId}/reports/{slotId}/field-notes"),
    ("get", "/exam-rooms/{roomId}/reports/{slotId}/file"),
    ("put", "/exam-rooms/{roomId}/reports/{slotId}/file"),
    ("post", "/exam-rooms/{roomId}/reports/{slotId}/submit"),
    ("post", "/exam-rooms/{roomId}/reports/{slotId}/verify"),
    ("post", "/exam-rooms/{roomId}/rotate-token"),
    ("get", "/exam-rooms/{roomId}/seats"),
    ("post", "/exam-rooms/{roomId}/seats"),
    ("post", "/exam-rooms/{roomId}/seats/{studentId}/allow-late"),
    ("get", "/exam-rooms/{roomId}/supervisors"),
    ("post", "/exam-rooms/{roomId}/supervisors"),
    (
        "post",
        "/exam-rooms/{roomId}/supervisors/{slotId}/substitute",
    ),
    ("get", "/exam-schedules"),
    ("post", "/exam-schedules"),
    ("get", "/exam-schedules/{id}"),
    ("patch", "/exam-schedules/{id}"),
    ("get", "/exam-schedules/{id}/absentees"),
    ("get", "/exam-schedules/{id}/access-code"),
    ("post", "/exam-schedules/{id}/access-code/rotate"),
    ("post", "/exam-schedules/{id}/cancel"),
    ("post", "/exam-schedules/{id}/makeups"),
    ("get", "/exam-schedules/{id}/participants"),
    ("post", "/exam-schedules/{id}/participants"),
    ("delete", "/exam-schedules/{id}/participants/{studentId}"),
    ("get", "/exam-schedules/{id}/sessions"),
    ("get", "/exam-sessions/{id}/audit-logs"),
    ("post", "/exam-sessions/{id}/extend-time"),
    ("post", "/exam-sessions/{id}/release"),
    ("post", "/exam-sessions/{id}/reopen"),
    ("post", "/exam-sessions/{id}/reset"),
    ("get", "/exam-sessions/{id}/timeline"),
    ("get", "/health"),
    ("get", "/me/exams"),
    ("post", "/me/exams/{scheduleId}/sessions"),
    ("get", "/public/seb-configs/{id}/file"),
    ("get", "/seb-configs"),
    ("post", "/seb-configs"),
    ("get", "/seb-configs/active"),
    ("post", "/seb-configs/check"),
    ("post", "/seb-configs/generate"),
    ("delete", "/seb-configs/{id}"),
    ("patch", "/seb-configs/{id}"),
    ("get", "/student-exams/{sessionId}/answers"),
    ("post", "/student-exams/{sessionId}/answers"),
    ("post", "/student-exams/{sessionId}/answers/batch"),
    ("post", "/student-exams/{sessionId}/events"),
    ("get", "/student-exams/{sessionId}/files/{fileId}"),
    ("post", "/student-exams/{sessionId}/heartbeat"),
    ("get", "/student-exams/{sessionId}/questions"),
    ("post", "/student-exams/{sessionId}/resume"),
    ("post", "/student-exams/{sessionId}/submit"),
    ("post", "/student-exams/{sessionId}/suspension"),
    ("post", "/student-exams/{sessionId}/violations"),
];

#[derive(Default)]
struct NoopStorage;

#[async_trait]
impl ObjectStoragePort for NoopStorage {
    async fn put(&self, _key: &str, _bytes: Vec<u8>, _content_type: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _key: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("missing"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

struct BarrierPublisher {
    entered: Arc<Notify>,
    release: Arc<Notify>,
    armed: Mutex<bool>,
}

impl BarrierPublisher {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            entered: Arc::new(Notify::new()),
            release: Arc::new(Notify::new()),
            armed: Mutex::new(true),
        })
    }

    fn disarm(&self) {
        if let Ok(mut guard) = self.armed.lock() {
            *guard = false;
        }
    }
}

#[async_trait]
impl ScorePublisherPort for BarrierPublisher {
    async fn publish(&self, _payload: &ExamScorePayload) -> PublishOutcome {
        let should_wait = self.armed.lock().is_ok_and(|g| *g);
        if should_wait {
            self.entered.notify_one();
            self.release.notified().await;
        }
        PublishOutcome::Sent
    }
}

fn make_state(
    pool: PgPool,
    mock_uri: &str,
    publisher: Option<Arc<dyn ScorePublisherPort>>,
) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let score_publisher = publisher.unwrap_or_else(|| {
        Arc::new(HttpScorePublisher::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        ))
    });
    Ok(ExamState {
        pool,
        tz: Jakarta,
        access_code_secret: SECRET.to_owned(),
        allowed_origins: vec![ALLOWED_ORIGIN.to_owned()],
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage: Arc::new(NoopStorage),
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        hr: Arc::new(HttpHrLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher,
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    })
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

fn collect_operations(paths: &Map<String, Value>) -> BTreeSet<(String, String)> {
    let mut ops = BTreeSet::new();
    for (route, item) in paths {
        if let Some(obj) = item.as_object() {
            for verb in HTTP_METHODS {
                if obj.contains_key(verb) {
                    ops.insert((verb.to_owned(), route.clone()));
                }
            }
        }
    }
    ops
}

fn assert_unique_operation_ids(paths: &Map<String, Value>, expected_count: usize) {
    let mut ids = HashSet::new();
    for (route, item) in paths {
        if let Some(obj) = item.as_object() {
            for verb in HTTP_METHODS {
                if let Some(op) = obj.get(verb).and_then(Value::as_object) {
                    let op_id = op
                        .get("operationId")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    assert!(!op_id.is_empty(), "missing operationId for {verb} {route}");
                    assert!(
                        ids.insert(op_id.to_owned()),
                        "duplicate operationId {op_id} on {verb} {route}"
                    );
                }
            }
        }
    }
    assert_eq!(ids.len(), expected_count);
}

#[test]
fn openapi_matches_legacy_126_ops_across_105_paths_version_refs_and_determinism() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.title, "241 Exam Service API");
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));

    let rendered_a = render_openapi_json()?;
    let rendered_b = render_openapi_json()?;
    assert_eq!(rendered_a, rendered_b);
    assert!(rendered_a.ends_with('\n'));

    let raw: Value = serde_json::from_str(&rendered_a)?;
    let paths = raw
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("missing paths")?;
    assert_eq!(paths.len(), 105);

    let actual_ops = collect_operations(paths);
    let expected_ops: BTreeSet<(String, String)> = EXPECTED_OPERATIONS
        .iter()
        .map(|(m, p)| ((*m).to_owned(), (*p).to_owned()))
        .collect();
    assert_eq!(actual_ops.len(), 126);
    assert_eq!(actual_ops, expected_ops);
    assert_unique_operation_ids(paths, 126);

    let schemas = raw
        .pointer("/components/schemas")
        .and_then(Value::as_object)
        .ok_or("missing components.schemas")?;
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

fn assert_cors_headers_present(headers: &axum::http::HeaderMap) {
    let allow_methods = headers
        .get(ACCESS_CONTROL_ALLOW_METHODS)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    for verb in ["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"] {
        assert!(allow_methods.contains(verb), "missing CORS method {verb}");
    }
    let allow_headers = headers
        .get(ACCESS_CONTROL_ALLOW_HEADERS)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    for required in [
        "authorization",
        "content-type",
        "x-device-id",
        "x-client-platform",
        "x-safeexambrowser-configkeyhash",
        "x-safeexambrowser-requesthash",
    ] {
        assert!(
            allow_headers.contains(required),
            "missing CORS header {required} in {allow_headers}"
        );
    }
}

async fn assert_cors_preflight_allowed(app: &Router) -> TestResult {
    let ok_req = Request::builder()
        .method(Method::OPTIONS)
        .uri(format!("/student-exams/{}/answers/batch", Uuid::new_v4()))
        .header(ORIGIN, ALLOWED_ORIGIN)
        .header(ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(
            ACCESS_CONTROL_REQUEST_HEADERS,
            "Authorization, Content-Type, X-Device-Id, X-Client-Platform, X-SafeExamBrowser-ConfigKeyHash, X-SafeExamBrowser-RequestHash",
        )
        .body(Body::empty())?;
    let ok_resp = app.clone().oneshot(ok_req).await?;
    assert_eq!(ok_resp.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        ok_resp
            .headers()
            .get(ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some(ALLOWED_ORIGIN)
    );
    assert_eq!(
        ok_resp
            .headers()
            .get(ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .and_then(|v| v.to_str().ok()),
        Some("true")
    );
    assert!(ok_resp.headers().contains_key(VARY));
    assert_cors_headers_present(ok_resp.headers());
    Ok(())
}

async fn assert_cors_preflight(app: &Router) -> TestResult {
    assert_cors_preflight_allowed(app).await?;
    let bad_req = Request::builder()
        .method(Method::OPTIONS)
        .uri("/exam-packages")
        .header(ORIGIN, "https://evil.example")
        .header(ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())?;
    let bad_resp = app.clone().oneshot(bad_req).await?;
    assert!(
        bad_resp
            .headers()
            .get(ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn router_builds_without_collision_and_serves_health_and_cors(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let state = make_state(pool, &server.uri(), None)?;
    let app = build_router(state);

    let health_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .header(ORIGIN, ALLOWED_ORIGIN)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(health_resp.status(), StatusCode::OK);
    assert!(health_resp.headers().contains_key("x-request-id"));
    assert_eq!(
        health_resp
            .headers()
            .get(ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some(ALLOWED_ORIGIN)
    );
    let health_body = to_bytes(health_resp.into_body(), 64 * 1024).await?;
    let health_json: Value = serde_json::from_slice(&health_body)?;
    assert_eq!(health_json["status"], "ok");

    let evil_health = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .header(ORIGIN, "https://evil.example")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(evil_health.status(), StatusCode::OK);
    assert!(
        evil_health
            .headers()
            .get(ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );

    assert_cors_preflight(&app).await?;

    let seb_get = app
        .clone()
        .oneshot(Request::builder().uri("/seb-configs").body(Body::empty())?)
        .await?;
    assert_eq!(seb_get.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

async fn send_sized(
    app: &Router,
    method: Method,
    uri: &str,
    content_type: &str,
    size: usize,
) -> Result<axum::response::Response, Box<dyn std::error::Error>> {
    let payload = vec![b'a'; size];
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header(ORIGIN, ALLOWED_ORIGIN)
                .header(CONTENT_TYPE, content_type)
                .header(CONTENT_LENGTH, payload.len())
                .body(Body::from(payload))?,
        )
        .await?;
    Ok(resp)
}

async fn assert_413_json_envelope(
    resp: axum::response::Response,
    expected_msg: &str,
) -> TestResult {
    assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        resp.headers()
            .get(ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some(ALLOWED_ORIGIN)
    );
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(
        content_type.starts_with("application/json"),
        "expected JSON 413 Content-Type, got {content_type:?}"
    );
    let bytes = to_bytes(resp.into_body(), 64 * 1024).await?;
    let body: Value = serde_json::from_slice(&bytes)?;
    assert_eq!(
        body,
        json!({
            "statusCode": 413,
            "message": expected_msg,
            "data": null
        })
    );
    Ok(())
}

async fn assert_tier_limit(
    app: &Router,
    verb: Method,
    uri: &str,
    content_type: &str,
    under_limit: usize,
    over_limit: usize,
    expected_msg: &str,
) -> TestResult {
    let over_resp = send_sized(app, verb.clone(), uri, content_type, over_limit).await?;
    assert_413_json_envelope(over_resp, expected_msg).await?;
    let under_resp = send_sized(app, verb, uri, content_type, under_limit).await?;
    assert_eq!(under_resp.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

async fn assert_upload_body_limits(app: &Router) -> TestResult {
    let mib = 1024 * 1024;
    let mp = "multipart/form-data; boundary=b";
    let offline_uri = format!("/exam-offline/schedules/{}/import", Uuid::new_v4());
    for uri in ["/seb-configs", offline_uri.as_str()] {
        assert_tier_limit(
            app,
            Method::POST,
            uri,
            mp,
            mib + 512 * 1024,
            2 * mib + 128,
            "Ukuran berkas maksimal 1 MB",
        )
        .await?;
    }
    assert_tier_limit(
        app,
        Method::POST,
        "/exam-files",
        mp,
        2 * mib + 512 * 1024,
        3 * mib + 128,
        "Ukuran gambar maksimal 2 MB",
    )
    .await?;
    let report_uri = format!(
        "/exam-rooms/{}/reports/{}/submit",
        Uuid::new_v4(),
        Uuid::new_v4()
    );
    let attendance_uri = format!("/exam-events/{}/attendance-files", Uuid::new_v4());
    for (verb, uri) in [
        (Method::POST, "/exam-imports"),
        (Method::POST, report_uri.as_str()),
        (Method::PUT, attendance_uri.as_str()),
    ] {
        assert_tier_limit(
            app,
            verb,
            uri,
            mp,
            4 * mib,
            11 * mib + 128,
            "Ukuran berkas maksimal 10 MB",
        )
        .await?;
    }
    Ok(())
}

async fn assert_all_body_limit_tiers(app: &Router) -> TestResult {
    let mib = 1024 * 1024;
    let std_msg = "Ukuran permintaan melebihi batas maksimal";
    let std_resp = send_sized(
        app,
        Method::POST,
        "/exam-packages",
        "application/json",
        mib + 128,
    )
    .await?;
    assert_413_json_envelope(std_resp, std_msg).await?;
    let batch_uri = format!("/student-exams/{}/answers/batch", Uuid::new_v4());
    assert_tier_limit(
        app,
        Method::POST,
        &batch_uri,
        "application/json",
        mib + 512 * 1024,
        2 * mib + 128,
        std_msg,
    )
    .await?;
    assert_upload_body_limits(app).await
}

#[sqlx::test(migrations = "./migrations")]
async fn router_enforces_explicit_per_subrouter_body_limits_and_timeouts(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(250))
                .set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": Uuid::new_v4().to_string(),
                        "identifier": "admin@mts241",
                        "sessionId": "sess-1",
                        "roles": [],
                        "permissions": ["exam-settings.manage", "exam-schedules.read"]
                    }
                })),
        )
        .mount(&server)
        .await;

    let mut state = make_state(pool, &server.uri(), None)?;
    state.bulk_request_timeout = Duration::from_millis(120);
    let app = build_router(state);

    assert_all_body_limit_tiers(&app).await?;

    let bulk_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/exam-activities/readiness?day=2026-12-10")
                .header(AUTHORIZATION, "Bearer tok")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(bulk_resp.status(), StatusCode::REQUEST_TIMEOUT);
    assert!(bulk_resp.headers().contains_key("x-request-id"));

    let std_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/exam-policy-presets")
                .header(AUTHORIZATION, "Bearer tok")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(std_resp.status(), StatusCode::OK);
    Ok(())
}

struct JobSeed {
    activity: Uuid,
    due_session: Uuid,
    pub_session: Uuid,
    offline_result: Uuid,
    classroom: Uuid,
    grade: Uuid,
    subject: Uuid,
    student: Uuid,
    enrollment: Uuid,
    semester: Uuid,
}

fn default_policy_json() -> Value {
    json!({
        "violationLimit": 3,
        "focusThresholdMs": 10_000,
        "heartbeatIntervalMs": 15_000,
        "gapRecordedMs": 60_000,
        "gapTokenMs": 300_000,
        "gapViolationFrom": 2,
        "tokenSlotSeconds": 600,
        "lateToleranceMinutes": 15,
        "minSubmitMinutes": 0,
        "autoOpenLeadMinutes": 5,
        "autoCloseGraceMinutes": 15,
        "shuffleQuestions": true,
        "shuffleChoices": true,
        "allowWeb": true
    })
}

async fn seed_online_job_fixtures(
    pool: &PgPool,
    ids: &JobSeed,
    actor_id: Uuid,
    policy: &Value,
) -> Result<(), sqlx::Error> {
    let now = Utc::now();
    let package_id = Uuid::new_v4();
    let online_sched_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, 'Paket Job', $2, $3, 'APPROVED', $4)",
    )
    .bind(package_id)
    .bind(ids.subject)
    .bind(ids.grade)
    .bind(actor_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, grade_id, subject_id, package_id, type, policy, starts_at, ends_at,
          duration_minutes, delivery_mode, auto_status, status, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'DAILY', $6, $7, $8, 60, 'ONLINE', TRUE, 'SCHEDULED', $9)",
    )
    .bind(ids.activity)
    .bind(ids.semester)
    .bind(ids.grade)
    .bind(ids.subject)
    .bind(package_id)
    .bind(policy)
    .bind(now - ChronoDuration::minutes(1))
    .bind(now + ChronoDuration::hours(1))
    .bind(actor_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at,
          duration_minutes, type, kind, activity_id, created_by_id)
         VALUES ($1, $2, 'ONLINE', $3, $4, $5, $6, 60, 'DAILY', 'REGULAR', $7, $8)",
    )
    .bind(online_sched_id)
    .bind(package_id)
    .bind(ids.classroom)
    .bind(ids.semester)
    .bind(now - ChronoDuration::hours(2))
    .bind(now - ChronoDuration::minutes(20))
    .bind(ids.activity)
    .bind(actor_id)
    .execute(pool)
    .await?;
    seed_online_sessions(pool, ids, online_sched_id).await
}

async fn seed_online_sessions(
    pool: &PgPool,
    ids: &JobSeed,
    online_sched_id: Uuid,
) -> Result<(), sqlx::Error> {
    let now = Utc::now();
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, enrollment_id, shuffle_seed, started_at,
          deadline, finalize_at, status)
         VALUES ($1, $2, $3, $4, $5, 'seed-due', $6, $7, $8, 'IN_PROGRESS')",
    )
    .bind(ids.due_session)
    .bind(online_sched_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(ids.enrollment)
    .bind(now - ChronoDuration::hours(2))
    .bind(now - ChronoDuration::minutes(30))
    .bind(now - ChronoDuration::minutes(5))
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, enrollment_id, shuffle_seed, started_at,
          deadline, finalize_at, status, submitted_at, graded_at, raw_score, max_score)
         VALUES ($1, $2, $3, $4, $5, 'seed-pub', $6, $7, $8, 'GRADED', $8, $8, 8.0, 10.0)",
    )
    .bind(ids.pub_session)
    .bind(online_sched_id)
    .bind(ids.student)
    .bind(Uuid::new_v4())
    .bind(ids.enrollment)
    .bind(now - ChronoDuration::hours(2))
    .bind(now - ChronoDuration::minutes(30))
    .bind(now - ChronoDuration::minutes(10))
    .execute(pool)
    .await?;
    sqlx::query("INSERT INTO score_publications (session_id, status) VALUES ($1, 'PENDING')")
        .bind(ids.pub_session)
        .execute(pool)
        .await?;
    Ok(())
}

async fn seed_offline_job_fixtures(
    pool: &PgPool,
    ids: &JobSeed,
    actor_id: Uuid,
    policy: &Value,
) -> Result<(), sqlx::Error> {
    let now = Utc::now();
    let offline_activity_id = Uuid::new_v4();
    let offline_sched_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, grade_id, subject_id, package_id, type, policy, starts_at, ends_at,
          duration_minutes, delivery_mode, offline_kind, max_score, auto_status, status, created_by_id)
         VALUES ($1, $2, $3, $4, NULL, 'DAILY', $5, $6, $7, 60, 'OFFLINE', 'WRITTEN', 100, FALSE, 'ACTIVE', $8)",
    )
    .bind(offline_activity_id)
    .bind(ids.semester)
    .bind(ids.grade)
    .bind(ids.subject)
    .bind(policy)
    .bind(now - ChronoDuration::hours(2))
    .bind(now + ChronoDuration::hours(2))
    .bind(actor_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at,
          duration_minutes, type, kind, activity_id, created_by_id)
         VALUES ($1, NULL, 'OFFLINE', $2, $3, $4, $5, 60, 'DAILY', 'REGULAR', $6, $7)",
    )
    .bind(offline_sched_id)
    .bind(ids.classroom)
    .bind(ids.semester)
    .bind(now - ChronoDuration::hours(2))
    .bind(now + ChronoDuration::hours(2))
    .bind(offline_activity_id)
    .bind(actor_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_offline_results
         (id, schedule_id, student_id, raw_score, entered_by_id, entered_at, publication_status)
         VALUES ($1, $2, $3, 85.0, $4, $5, 'PENDING')",
    )
    .bind(ids.offline_result)
    .bind(offline_sched_id)
    .bind(ids.student)
    .bind(actor_id)
    .bind(now - ChronoDuration::minutes(5))
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_job_fixtures(pool: &PgPool) -> Result<JobSeed, sqlx::Error> {
    let actor_id = Uuid::new_v4();
    let policy = default_policy_json();
    let ids = JobSeed {
        activity: Uuid::new_v4(),
        due_session: Uuid::new_v4(),
        pub_session: Uuid::new_v4(),
        offline_result: Uuid::new_v4(),
        classroom: Uuid::new_v4(),
        grade: Uuid::new_v4(),
        subject: Uuid::new_v4(),
        student: Uuid::new_v4(),
        enrollment: Uuid::new_v4(),
        semester: Uuid::new_v4(),
    };
    seed_online_job_fixtures(pool, &ids, actor_id, &policy).await?;
    seed_offline_job_fixtures(pool, &ids, actor_id, &policy).await?;
    Ok(ids)
}

async fn mount_student_lookups(server: &MockServer, ids: &JobSeed) {
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.student, "fullName": "Ahmad", "nis": "241001" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/active/{}", ids.student)))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": ids.enrollment,
                "studentId": ids.student,
                "classroomId": ids.classroom,
                "semesterId": ids.semester
            }
        })))
        .mount(server)
        .await;
}

async fn mount_publish_lookups(server: &MockServer, ids: &JobSeed) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"data": null})))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.classroom,
                "name": "7A",
                "gradeId": ids.grade,
                "academicYearId": Uuid::new_v4()
            }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/subjects/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.subject, "name": "Matematika" }]
        })))
        .mount(server)
        .await;
    mount_student_lookups(server, ids).await;
}

async fn assert_zero_advisory_locks(pool: &PgPool) -> Result<(), sqlx::Error> {
    let lock_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM pg_locks \
         WHERE locktype = 'advisory' \
         AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_one(pool)
    .await?;
    assert_eq!(lock_count, 0);
    Ok(())
}

async fn assert_single_flight_skips(state: &ExamState) -> TestResult {
    let held_flight = SingleFlight::new();
    let _guard = held_flight.try_acquire().ok_or("failed to acquire guard")?;
    assert_eq!(
        activity_lifecycle::run_once(state, &held_flight).await,
        TickOutcome::Skipped
    );
    assert_eq!(
        finalize_due_sessions::run_once(state, &held_flight).await,
        TickOutcome::Skipped
    );
    assert_eq!(
        publish_scores::run_once(state, &held_flight).await,
        TickOutcome::Skipped
    );
    assert_eq!(
        publish_offline_scores::run_once(state, &held_flight).await,
        TickOutcome::Skipped
    );
    Ok(())
}

async fn assert_concurrent_publish_overlap_skipped(
    state: &ExamState,
    barrier: &Arc<BarrierPublisher>,
    pub_session_id: Uuid,
) -> TestResult {
    let shared_flight = Arc::new(SingleFlight::new());
    let first_state = state.clone();
    let first_flight = Arc::clone(&shared_flight);
    let in_flight =
        tokio::spawn(async move { publish_scores::run_once(&first_state, &first_flight).await });
    barrier.entered.notified().await;
    assert_eq!(
        publish_scores::run_once(state, &shared_flight).await,
        TickOutcome::Skipped
    );
    barrier.disarm();
    barrier.release.notify_one();
    assert_eq!(in_flight.await?, TickOutcome::Completed);
    let pub_status: String =
        sqlx::query_scalar("SELECT status FROM score_publications WHERE session_id = $1")
            .bind(pub_session_id)
            .fetch_one(&state.pool)
            .await?;
    assert_eq!(pub_status, "SENT");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn background_jobs_run_real_ticks_skip_overlap_leave_zero_advisory_locks_and_shut_down_cleanly(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let ids = seed_job_fixtures(&pool).await?;
    mount_publish_lookups(&server, &ids).await;
    let barrier = BarrierPublisher::new();
    let state = make_state(pool.clone(), &server.uri(), Some(barrier.clone()))?;

    assert_single_flight_skips(&state).await?;

    let flight = SingleFlight::new();
    assert_eq!(
        activity_lifecycle::run_once(&state, &flight).await,
        TickOutcome::Completed
    );
    let act_status: String = sqlx::query_scalar("SELECT status FROM exam_activities WHERE id = $1")
        .bind(ids.activity)
        .fetch_one(&pool)
        .await?;
    assert_eq!(act_status, "ACTIVE");

    assert_eq!(
        finalize_due_sessions::run_once(&state, &flight).await,
        TickOutcome::Completed
    );
    let sess_status: String = sqlx::query_scalar("SELECT status FROM exam_sessions WHERE id = $1")
        .bind(ids.due_session)
        .fetch_one(&pool)
        .await?;
    assert_ne!(sess_status, "IN_PROGRESS");

    assert_concurrent_publish_overlap_skipped(&state, &barrier, ids.pub_session).await?;

    assert_eq!(
        publish_offline_scores::run_once(&state, &flight).await,
        TickOutcome::Completed
    );
    let offline_status: String =
        sqlx::query_scalar("SELECT publication_status FROM exam_offline_results WHERE id = $1")
            .bind(ids.offline_result)
            .fetch_one(&pool)
            .await?;
    assert_eq!(offline_status, "SENT");
    assert_zero_advisory_locks(&pool).await?;

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let handles = spawn_all(state, Duration::from_millis(25), shutdown_rx);
    assert_eq!(handles.len(), 4);
    tokio::time::sleep(Duration::from_millis(75)).await;
    let _ = shutdown_tx.send(true);
    tokio::time::timeout(Duration::from_secs(2), join_all(handles)).await?;
    assert_zero_advisory_locks(&pool).await?;
    Ok(())
}
