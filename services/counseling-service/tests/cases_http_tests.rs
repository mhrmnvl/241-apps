use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use counseling_service::app::build_router;
use counseling_service::platform::academic_lookup::HttpAcademicLookup;
use counseling_service::platform::hr_lookup::HttpHrLookup;
use counseling_service::platform::profile_lookup::HttpProfileLookup;
use counseling_service::platform::student_lookup::HttpStudentLookup;
use counseling_service::state::CounselingState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct DummyStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
}

#[async_trait]
impl ObjectStoragePort for DummyStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.objects.lock().await.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        self.objects
            .lock()
            .await
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

struct TestIds {
    case_read_user: Uuid,
    case_write_user: Uuid,
    session_read_user: Uuid,
    counselor_user: Uuid,
    student_id: Uuid,
    student_user_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
}

impl TestIds {
    fn generate() -> Self {
        Self {
            case_read_user: Uuid::new_v4(),
            case_write_user: Uuid::new_v4(),
            session_read_user: Uuid::new_v4(),
            counselor_user: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            student_user_id: Uuid::new_v4(),
            classroom_id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
        }
    }
}

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = CounselingState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-123".to_owned(),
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
        storage: Arc::new(DummyStorage::default()),
        student_lookup: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        hr_lookup: Arc::new(HttpHrLookup::new(client.clone(), mock_uri.to_owned())),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            client,
            mock_uri.to_owned(),
            Duration::ZERO,
        )),
    };
    Ok(build_router(state))
}

async fn mount_identity(server: &MockServer, token: &str, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "staff@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_tokens(server: &MockServer, ids: &TestIds) {
    mount_identity(
        server,
        "tok-case-read",
        ids.case_read_user,
        &["counseling-cases.read"],
    )
    .await;
    mount_identity(
        server,
        "tok-case-write",
        ids.case_write_user,
        &[
            "counseling-cases.read",
            "counseling-cases.create",
            "counseling-cases.update",
            "counseling-cases.delete",
        ],
    )
    .await;
    mount_identity(
        server,
        "tok-session-read",
        ids.session_read_user,
        &[
            "counseling-cases.read",
            "counseling-sessions.read-sensitive",
        ],
    )
    .await;
    mount_identity(
        server,
        "tok-counselor",
        ids.counselor_user,
        &[
            "counseling-cases.read",
            "counseling-cases.create",
            "counseling-cases.update",
            "counseling-cases.delete",
            "counseling-sessions.read-sensitive",
            "counseling-sessions.manage",
        ],
    )
    .await;
}

async fn mount_student_mocks(server: &MockServer, ids: &TestIds) {
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.student_id, "userId": ids.student_user_id, "nis": "2026001" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/students/directory"))
        .and(query_param("status", "ACTIVE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.student_id,
                "userId": ids.student_user_id,
                "nis": "2026001",
                "nisn": "0011223344",
                "activeClassroomId": ids.classroom_id
            }]
        })))
        .mount(server)
        .await;
}

async fn mount_academic_and_profile_mocks(server: &MockServer, ids: &TestIds) {
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.classroom_id, "code": "7A", "name": "VII-A", "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4() }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": ids.semester_id, "academicYearId": Uuid::new_v4(), "academicYearName": "2026/2027", "typeName": "Ganjil", "isActive": true }
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": ids.student_user_id, "name": "Ahmad Fauzi" },
                { "userId": ids.counselor_user, "name": "Ustadz Hasan" }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(server)
        .await;
}

async fn mount_all_defaults(server: &MockServer, ids: &TestIds) {
    mount_tokens(server, ids).await;
    mount_student_mocks(server, ids).await;
    mount_academic_and_profile_mocks(server, ids).await;
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {bearer}"));
    let payload = if let Some(val) = body {
        req = req.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn seed_incident(
    pool: &PgPool,
    student_id: Uuid,
    summary: &str,
) -> Result<Uuid, sqlx::Error> {
    let user_id = Uuid::new_v4();
    sqlx::query_scalar(
        "INSERT INTO student_incidents
            (kind, student_id, student_user_id, student_name_snapshot, occurred_on,
             severity, points, summary, reported_by_user_id, recorded_by_user_id)
         VALUES ('VIOLATION', $1, $2, 'Santri', '2026-08-10', 'LIGHT', 5, $3, $2, $2)
         RETURNING id",
    )
    .bind(student_id)
    .bind(user_id)
    .bind(summary)
    .fetch_one(pool)
    .await
}

async fn create_sample_case(
    app: &Router,
    ids: &TestIds,
    incident_ids: &[Uuid],
) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, created) = send_json(
        app,
        Method::POST,
        "/counseling-cases",
        "tok-counselor",
        Some(json!({
            "studentId": ids.student_id,
            "category": "DISCIPLINE",
            "source": "STUDENT_REQUEST",
            "title": "Pendampingan adaptasi asrama",
            "summary": "Ringkasan umum non-sensitif",
            "assignedCounselorUserId": ids.counselor_user,
            "openedOn": "2026-08-12",
            "incidentIds": incident_ids
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(created)
}

async fn assert_audit_logs_exclude_secrets(
    mock: &MockServer,
    required_actions: &[&str],
    forbidden: &[&str],
) -> TestResult {
    let requests = mock.received_requests().await.ok_or("no requests")?;
    let audit_bodies: Vec<Value> = requests
        .into_iter()
        .filter(|r| r.url.path() == "/audit-logs")
        .filter_map(|r| serde_json::from_slice(&r.body).ok())
        .collect();
    for action in required_actions {
        assert!(audit_bodies.iter().any(|b| b["action"] == *action));
    }
    for entry in audit_bodies {
        let serialized = serde_json::to_string(&entry)?;
        for token in forbidden {
            assert!(!serialized.contains(token));
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cases_privacy_isolates_confidential_sessions_from_case_readers(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri())?;
    let created = create_sample_case(&app, &ids, &[]).await?;
    assert_eq!(created["data"]["caseNumber"], "BK-2026-0001");
    assert_eq!(created["data"]["studentName"], "Ahmad Fauzi");
    assert_eq!(created["data"]["studentNis"], "2026001");
    assert_eq!(created["data"]["classroomName"], "VII-A");
    assert_eq!(created["data"]["assignedCounselorName"], "Ustadz Hasan");
    let case_id = created["data"]["id"].as_str().ok_or("missing case id")?;

    let (sess_403, _) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-case-write",
        Some(json!({ "sessionDate": "2026-08-13", "method": "INDIVIDUAL", "confidentialNotes": "x" })),
    )
    .await?;
    assert_eq!(sess_403, StatusCode::FORBIDDEN);

    let (sess_201, _) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-counselor",
        Some(json!({
            "sessionDate": "2026-08-13",
            "sessionTime": "09:15",
            "method": "INDIVIDUAL",
            "confidentialNotes": "RAHASIA_KONFIDENSIAL_SANTRI_991",
            "assessment": "Asesmen rahasia ABC",
            "actionPlan": "Rencana rahasia XYZ"
        })),
    )
    .await?;
    assert_eq!(sess_201, StatusCode::CREATED);

    let (detail_200, detail) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-cases/{case_id}"),
        "tok-case-read",
        None,
    )
    .await?;
    assert_eq!(detail_200, StatusCode::OK);
    assert_eq!(detail["data"]["sessionCount"], 1);
    let detail_raw = serde_json::to_string(&detail)?;
    assert!(!detail_raw.contains("confidentialNotes"));
    assert!(!detail_raw.contains("RAHASIA_KONFIDENSIAL_SANTRI_991"));

    let (list_200, listed) = send_json(
        &app,
        Method::GET,
        "/counseling-cases?sortBy=CASE_NUMBER&sortOrder=asc",
        "tok-case-read",
        None,
    )
    .await?;
    assert_eq!(list_200, StatusCode::OK);
    assert_eq!(listed["data"][0]["sessionCount"], 1);
    let list_raw = serde_json::to_string(&listed)?;
    assert!(!list_raw.contains("confidentialNotes"));
    assert!(!list_raw.contains("RAHASIA_KONFIDENSIAL_SANTRI_991"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cases_sessions_require_sensitive_read_and_never_leak_to_audit_logs(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri())?;
    let created = create_sample_case(&app, &ids, &[]).await?;
    let case_id = created["data"]["id"].as_str().ok_or("missing case id")?;

    let (sess_201, _) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-counselor",
        Some(json!({
            "sessionDate": "2026-08-13",
            "method": "INDIVIDUAL",
            "confidentialNotes": "RAHASIA_KONFIDENSIAL_SANTRI_991",
            "assessment": "Asesmen rahasia ABC",
            "actionPlan": "Rencana rahasia XYZ"
        })),
    )
    .await?;
    assert_eq!(sess_201, StatusCode::CREATED);

    let (read_sess_403, _) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-case-read",
        None,
    )
    .await?;
    assert_eq!(read_sess_403, StatusCode::FORBIDDEN);

    let (read_sess_200, sessions) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-session-read",
        None,
    )
    .await?;
    assert_eq!(read_sess_200, StatusCode::OK);
    assert_eq!(
        sessions["data"][0]["confidentialNotes"],
        "RAHASIA_KONFIDENSIAL_SANTRI_991"
    );

    assert_audit_logs_exclude_secrets(
        &mock,
        &["counseling.session.created"],
        &[
            "RAHASIA_KONFIDENSIAL_SANTRI_991",
            "Asesmen rahasia ABC",
            "Rencana rahasia XYZ",
            "confidentialNotes",
        ],
    )
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cases_incident_sync_and_closed_on_transitions_work(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let inc1 = seed_incident(&pool, ids.student_id, "Terlambat upacara").await?;
    let inc2 = seed_incident(&pool, ids.student_id, "Seragam tidak rapi").await?;
    let other_inc = seed_incident(&pool, Uuid::new_v4(), "Insiden santri lain").await?;
    let app = make_app(pool, &mock.uri())?;

    let (bad_400, _) = send_json(
        &app,
        Method::POST,
        "/counseling-cases",
        "tok-case-write",
        Some(json!({
            "studentId": ids.student_id,
            "category": "DISCIPLINE",
            "source": "STUDENT_AFFAIRS",
            "title": "Insiden salah santri",
            "incidentIds": [other_inc]
        })),
    )
    .await?;
    assert_eq!(bad_400, StatusCode::BAD_REQUEST);

    let created = create_sample_case(&app, &ids, &[inc1]).await?;
    let case_id = created["data"]["id"].as_str().ok_or("missing id")?;
    assert_eq!(created["data"]["incidentCount"], 1);

    let (sync_400, _) = send_json(
        &app,
        Method::PUT,
        &format!("/counseling-cases/{case_id}/incidents"),
        "tok-case-write",
        Some(json!({ "incidentIds": [other_inc] })),
    )
    .await?;
    assert_eq!(sync_400, StatusCode::BAD_REQUEST);

    let (sync_200, synced) = send_json(
        &app,
        Method::PUT,
        &format!("/counseling-cases/{case_id}/incidents"),
        "tok-case-write",
        Some(json!({ "incidentIds": [inc1, inc2] })),
    )
    .await?;
    assert_eq!(sync_200, StatusCode::OK);
    assert_eq!(synced["data"]["incidentCount"], 2);

    let (_, resolved) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-cases/{case_id}"),
        "tok-case-write",
        Some(json!({ "status": "RESOLVED" })),
    )
    .await?;
    assert!(resolved["data"]["closedOn"].is_string());

    let (_, reopened) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-cases/{case_id}"),
        "tok-case-write",
        Some(json!({ "status": "IN_PROGRESS" })),
    )
    .await?;
    assert!(reopened["data"]["closedOn"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cases_sessions_require_manage_and_audit_updates(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri())?;
    let created = create_sample_case(&app, &ids, &[]).await?;
    let case_id = created["data"]["id"].as_str().ok_or("missing id")?;
    let (_, sess) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-counselor",
        Some(json!({ "sessionDate": "2026-08-14", "method": "MEDIATION", "confidentialNotes": "Awal" })),
    )
    .await?;
    let sess_id = sess["data"]["id"].as_str().ok_or("missing sess id")?;

    for bearer in ["tok-case-write", "tok-session-read"] {
        let uri = format!("/counseling-cases/{case_id}/sessions/{sess_id}");
        let (p_403, _) = send_json(
            &app,
            Method::PATCH,
            &uri,
            bearer,
            Some(json!({ "confidentialNotes": "x" })),
        )
        .await?;
        let (d_403, _) = send_json(&app, Method::DELETE, &uri, bearer, None).await?;
        assert_eq!(p_403, StatusCode::FORBIDDEN);
        assert_eq!(d_403, StatusCode::FORBIDDEN);
    }

    let (patch_200, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-cases/{case_id}/sessions/{sess_id}"),
        "tok-counselor",
        Some(json!({
            "confidentialNotes": "Catatan sesi diperbarui",
            "assessment": "Asesmen rahasia PATCH",
            "actionPlan": "Rencana rahasia PATCH",
            "location": "Aula"
        })),
    )
    .await?;
    assert_eq!(patch_200, StatusCode::OK);
    assert_eq!(
        patched["data"]["confidentialNotes"],
        "Catatan sesi diperbarui"
    );
    assert_audit_logs_exclude_secrets(
        &mock,
        &["counseling.session.updated"],
        &[
            "Catatan sesi diperbarui",
            "Asesmen rahasia PATCH",
            "Rencana rahasia PATCH",
            "confidentialNotes",
        ],
    )
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cases_sessions_update_delete_and_soft_delete_cascade(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri())?;
    let created = create_sample_case(&app, &ids, &[]).await?;
    let case_id = created["data"]["id"].as_str().ok_or("missing id")?;
    let (sess_201, sess) = send_json(
        &app,
        Method::POST,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-counselor",
        Some(json!({ "sessionDate": "2026-08-14", "method": "MEDIATION", "confidentialNotes": "Awal" })),
    )
    .await?;
    assert_eq!(sess_201, StatusCode::CREATED);
    let sess_id = sess["data"]["id"].as_str().ok_or("missing sess id")?;

    let (del_sess_200, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-cases/{case_id}/sessions/{sess_id}"),
        "tok-counselor",
        None,
    )
    .await?;
    assert_eq!(del_sess_200, StatusCode::OK);

    let (del_case_200, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/counseling-cases/{case_id}"),
        "tok-case-write",
        None,
    )
    .await?;
    assert_eq!(del_case_200, StatusCode::OK);

    let (get_404, _) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-cases/{case_id}"),
        "tok-case-read",
        None,
    )
    .await?;
    let (sess_404, _) = send_json(
        &app,
        Method::GET,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-session-read",
        None,
    )
    .await?;
    assert_eq!(get_404, StatusCode::NOT_FOUND);
    assert_eq!(sess_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn case_create_returns_400_when_student_missing(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_identity(
        &mock,
        "tok-case-write",
        ids.case_write_user,
        &["counseling-cases.create"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&mock)
        .await;
    let app = make_app(pool, &mock.uri())?;
    let (status, body) = send_json(
        &app,
        Method::POST,
        "/counseling-cases",
        "tok-case-write",
        Some(json!({
            "studentId": ids.student_id,
            "category": "PERSONAL",
            "source": "STUDENT_REQUEST",
            "title": "Test"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "STUDENT_NOT_FOUND");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn case_create_fails_closed_with_503_when_student_lookup_down(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_identity(
        &mock,
        "tok-case-write",
        ids.case_write_user,
        &["counseling-cases.create"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&mock)
        .await;
    let app = make_app(pool, &mock.uri())?;
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/counseling-cases",
        "tok-case-write",
        Some(json!({
            "studentId": ids.student_id,
            "category": "PERSONAL",
            "source": "STUDENT_REQUEST",
            "title": "Test"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn committed_updates_succeed_and_audit_when_profile_lookup_returns_503(
    pool: PgPool,
) -> TestResult {
    let healthy = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&healthy, &ids).await;
    let app_ok = make_app(pool.clone(), &healthy.uri())?;
    let created = create_sample_case(&app_ok, &ids, &[]).await?;
    let case_id = created["data"]["id"].as_str().ok_or("missing case id")?;
    let (sess_201, sess) = send_json(
        &app_ok,
        Method::POST,
        &format!("/counseling-cases/{case_id}/sessions"),
        "tok-counselor",
        Some(json!({ "sessionDate": "2026-08-14", "method": "INDIVIDUAL", "confidentialNotes": "Awal" })),
    )
    .await?;
    assert_eq!(sess_201, StatusCode::CREATED);
    let sess_id = sess["data"]["id"].as_str().ok_or("missing sess id")?;

    let degraded = MockServer::start().await;
    mount_tokens(&degraded, &ids).await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&degraded)
        .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(&degraded)
        .await;

    let app_degraded = make_app(pool, &degraded.uri())?;
    let (case_200, case_patched) = send_json(
        &app_degraded,
        Method::PATCH,
        &format!("/counseling-cases/{case_id}"),
        "tok-case-write",
        Some(json!({ "title": "Judul saat profil gangguan" })),
    )
    .await?;
    assert_eq!(case_200, StatusCode::OK);
    assert!(case_patched["data"]["assignedCounselorName"].is_null());

    let (sess_200, sess_patched) = send_json(
        &app_degraded,
        Method::PATCH,
        &format!("/counseling-cases/{case_id}/sessions/{sess_id}"),
        "tok-counselor",
        Some(json!({ "confidentialNotes": "Catatan tersimpan walau profil 503" })),
    )
    .await?;
    assert_eq!(sess_200, StatusCode::OK);
    assert!(sess_patched["data"]["counselorName"].is_null());
    assert_audit_logs_exclude_secrets(
        &degraded,
        &["counseling.case.updated", "counseling.session.updated"],
        &["Catatan tersimpan walau profil 503"],
    )
    .await?;
    Ok(())
}
