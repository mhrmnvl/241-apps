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
    read_user: Uuid,
    manage_user: Uuid,
    other_user: Uuid,
    student_id: Uuid,
    student_user_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
}

impl TestIds {
    fn generate() -> Self {
        Self {
            read_user: Uuid::new_v4(),
            manage_user: Uuid::new_v4(),
            other_user: Uuid::new_v4(),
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
        "tok-read",
        ids.read_user,
        &["counseling-gate-passes.read"],
    )
    .await;
    mount_identity(
        server,
        "tok-manage",
        ids.manage_user,
        &[
            "counseling-gate-passes.read",
            "counseling-gate-passes.manage",
        ],
    )
    .await;
    mount_identity(
        server,
        "tok-other",
        ids.other_user,
        &["counseling-ethics.read"],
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
                { "userId": ids.manage_user, "name": "Ustadz Piket" }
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
    bearer: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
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

#[sqlx::test(migrations = "./migrations")]
async fn gate_passes_permissions_and_late_entry_rejected(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri())?;

    let (unauth, _) = send_json(&app, Method::GET, "/counseling-gate-passes", None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (forbidden_read, _) = send_json(
        &app,
        Method::GET,
        "/counseling-gate-passes",
        Some("tok-other"),
        None,
    )
    .await?;
    assert_eq!(forbidden_read, StatusCode::FORBIDDEN);

    let (forbidden_write, _) = send_json(
        &app,
        Method::POST,
        "/counseling-gate-passes",
        Some("tok-read"),
        Some(json!({
            "studentId": ids.student_id, "passDate": "2026-08-12",
            "direction": "EXIT_RETURN", "reasonCategory": "FAMILY",
            "reason": "Acara", "departureTime": "09:00"
        })),
    )
    .await?;
    assert_eq!(forbidden_write, StatusCode::FORBIDDEN);

    let (late_status, _) = send_json(
        &app,
        Method::POST,
        "/counseling-gate-passes",
        Some("tok-manage"),
        Some(json!({
            "studentId": ids.student_id, "passDate": "2026-08-12",
            "direction": "LATE_ENTRY", "reasonCategory": "OTHER",
            "reason": "Terlambat", "departureTime": "07:30"
        })),
    )
    .await?;
    assert!(late_status.is_client_error());
    Ok(())
}

async fn create_exit_return_pass(
    app: &Router,
    ids: &TestIds,
) -> Result<String, Box<dyn std::error::Error>> {
    let (st_exit_ret, created_ret) = send_json(
        app,
        Method::POST,
        "/counseling-gate-passes",
        Some("tok-manage"),
        Some(json!({
            "studentId": ids.student_id, "passDate": "2026-08-12",
            "direction": "EXIT_RETURN", "reasonCategory": "ILLNESS",
            "reason": "Berobat ke klinik", "departureTime": "09:15",
            "expectedReturnTime": "11:30", "pickupPersonName": "Ibu Fatimah",
            "pickupPersonRelation": "Ibu"
        })),
    )
    .await?;
    assert_eq!(st_exit_ret, StatusCode::CREATED);
    assert_eq!(created_ret["data"]["passNumber"], "IZ-2026-0001");
    assert_eq!(created_ret["data"]["status"], "OUT");
    assert_eq!(created_ret["data"]["studentNameSnapshot"], "Ahmad Fauzi");
    assert_eq!(created_ret["data"]["classroomNameSnapshot"], "VII-A");
    assert_eq!(
        created_ret["data"]["semesterId"],
        ids.semester_id.to_string()
    );
    assert_eq!(created_ret["data"]["approvedByName"], "Ustadz Piket");
    Ok(created_ret["data"]["id"]
        .as_str()
        .ok_or("missing")?
        .to_owned())
}

async fn create_sample_passes(
    app: &Router,
    ids: &TestIds,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let pass_ret_id = create_exit_return_pass(app, ids).await?;
    let (st_early, created_early) = send_json(
        app,
        Method::POST,
        "/counseling-gate-passes",
        Some("tok-manage"),
        Some(json!({
            "studentId": ids.student_id, "passDate": "2026-08-13",
            "direction": "EXIT_EARLY", "reasonCategory": "FAMILY",
            "reason": "Pulang cepat acara keluarga", "departureTime": "10:00"
        })),
    )
    .await?;
    assert_eq!(st_early, StatusCode::CREATED);
    assert_eq!(created_early["data"]["passNumber"], "IZ-2026-0002");
    assert_eq!(created_early["data"]["status"], "COMPLETED");
    Ok((
        pass_ret_id,
        created_early["data"]["id"]
            .as_str()
            .ok_or("missing")?
            .to_owned(),
    ))
}

#[sqlx::test(migrations = "./migrations")]
async fn gate_passes_create_transitions_list_and_delete(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri())?;
    let (pass_ret_id, pass_early_id) = create_sample_passes(&app, &ids).await?;

    let (bad_ret, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-gate-passes/{pass_ret_id}"),
        Some("tok-manage"),
        Some(json!({ "status": "RETURNED" })),
    )
    .await?;
    assert_eq!(bad_ret, StatusCode::BAD_REQUEST);

    let (ok_ret, returned_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-gate-passes/{pass_ret_id}"),
        Some("tok-manage"),
        Some(json!({ "status": "RETURNED", "actualReturnTime": "11:45" })),
    )
    .await?;
    assert_eq!(ok_ret, StatusCode::OK);
    assert_eq!(returned_body["data"]["status"], "RETURNED");
    assert_eq!(returned_body["data"]["actualReturnTime"], "11:45");

    let (bad_cancel_ret, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-gate-passes/{pass_ret_id}"),
        Some("tok-manage"),
        Some(json!({ "status": "CANCELLED" })),
    )
    .await?;
    assert_eq!(bad_cancel_ret, StatusCode::CONFLICT);

    let (ok_cancel_early, cancelled_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-gate-passes/{pass_early_id}"),
        Some("tok-manage"),
        Some(json!({ "status": "CANCELLED", "notes": "Dibatalkan orang tua" })),
    )
    .await?;
    assert_eq!(ok_cancel_early, StatusCode::OK);
    assert_eq!(cancelled_body["data"]["status"], "CANCELLED");

    verify_list_and_get(&app, ids.student_id, &pass_ret_id).await?;
    verify_delete(&app, &pass_early_id).await
}

async fn verify_list_and_get(app: &Router, student_id: Uuid, pass_ret_id: &str) -> TestResult {
    let (list_st, list_body) = send_json(
        app,
        Method::GET,
        &format!(
            "/counseling-gate-passes?studentId={student_id}&direction=EXIT_RETURN&status=RETURNED&sortBy=departureTime&sortOrder=asc"
        ),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 1);
    assert_eq!(list_body["data"][0]["id"], pass_ret_id);

    let (get_st, get_body) = send_json(
        app,
        Method::GET,
        &format!("/counseling-gate-passes/{pass_ret_id}"),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(get_st, StatusCode::OK);
    assert_eq!(get_body["data"]["passNumber"], "IZ-2026-0001");
    Ok(())
}

async fn verify_delete(app: &Router, pass_early_id: &str) -> TestResult {
    let (del_forbidden, _) = send_json(
        app,
        Method::DELETE,
        &format!("/counseling-gate-passes/{pass_early_id}"),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(del_forbidden, StatusCode::FORBIDDEN);

    let (del_ok, _) = send_json(
        app,
        Method::DELETE,
        &format!("/counseling-gate-passes/{pass_early_id}"),
        Some("tok-manage"),
        None,
    )
    .await?;
    assert_eq!(del_ok, StatusCode::OK);

    let (get_deleted, _) = send_json(
        app,
        Method::GET,
        &format!("/counseling-gate-passes/{pass_early_id}"),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(get_deleted, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn gate_pass_update_degrades_gracefully_when_profile_lookup_fails(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let ids = TestIds::generate();
    mount_all_defaults(&mock, &ids).await;
    let app = make_app(pool, &mock.uri())?;

    let (st, created) = send_json(
        &app,
        Method::POST,
        "/counseling-gate-passes",
        Some("tok-manage"),
        Some(json!({
            "studentId": ids.student_id,
            "passDate": "2026-08-12",
            "direction": "EXIT_RETURN",
            "reasonCategory": "OTHER",
            "reason": "Izin sebentar",
            "departureTime": "08:30"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let pass_id = created["data"]["id"].as_str().ok_or("missing id")?;

    mock.reset().await;
    mount_identity(
        &mock,
        "tok-manage",
        ids.manage_user,
        &["counseling-gate-passes.manage"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(&mock)
        .await;

    let (patch_st, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/counseling-gate-passes/{pass_id}"),
        Some("tok-manage"),
        Some(json!({ "status": "RETURNED", "actualReturnTime": "09:45" })),
    )
    .await?;
    assert_eq!(patch_st, StatusCode::OK);
    assert_eq!(patched["data"]["status"], "RETURNED");
    assert!(patched["data"]["approvedByName"].is_null());
    Ok(())
}
