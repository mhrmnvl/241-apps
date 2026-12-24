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

struct RefTestIds {
    dash_user: Uuid,
    other_user: Uuid,
    student_id: Uuid,
    student_user_id: Uuid,
    student_no_class_id: Uuid,
    student_no_class_user_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    emp_id: Uuid,
    emp_user_id: Uuid,
}

impl RefTestIds {
    fn generate() -> Self {
        Self {
            dash_user: Uuid::new_v4(),
            other_user: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            student_user_id: Uuid::new_v4(),
            student_no_class_id: Uuid::new_v4(),
            student_no_class_user_id: Uuid::new_v4(),
            classroom_id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
            emp_id: Uuid::new_v4(),
            emp_user_id: Uuid::new_v4(),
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

async fn mount_tokens(server: &MockServer, ids: &RefTestIds) {
    mount_identity(
        server,
        "tok-dash",
        ids.dash_user,
        &["counseling-dashboard.read"],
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

async fn mount_student_mocks(server: &MockServer, ids: &RefTestIds) {
    Mock::given(method("GET"))
        .and(path("/students/options"))
        .and(query_param("search", "Ahmad"))
        .and(query_param("limit", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "id": ids.student_id, "userId": ids.student_user_id,
                    "nis": "241001", "nisn": "001122", "status": "ACTIVE",
                    "gradeName": "Kelas 8", "name": "Ahmad Fauzi"
                },
                {
                    "id": ids.student_no_class_id, "userId": ids.student_no_class_user_id,
                    "nis": "241002", "status": "ACTIVE", "name": "Ahmad Zaki"
                }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/students/directory"))
        .and(query_param("status", "ACTIVE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.student_id, "userId": ids.student_user_id,
                "nis": "241001", "nisn": "001122", "activeClassroomId": ids.classroom_id
            }]
        })))
        .mount(server)
        .await;
}

async fn mount_student_personal_data_mocks(server: &MockServer, ids: &RefTestIds) {
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .and(body_json(json!({ "ids": [ids.student_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.student_id, "userId": ids.student_user_id, "nis": "241001" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/personal-data/by-ids"))
        .and(body_json(json!({ "ids": [ids.student_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.student_id, "userId": ids.student_user_id,
                "father": { "name": "H. Abdullah", "occupation": "Wiraswasta" },
                "mother": { "name": "Hj. Fatimah", "occupation": null },
                "guardian": { "name": "Ustadz Hasan", "occupation": null }
            }]
        })))
        .mount(server)
        .await;
}

async fn mount_hr_and_profile_mocks(server: &MockServer, ids: &RefTestIds) {
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.classroom_id, "code": "8A", "name": "VIII-A", "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4() }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/semesters/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.semester_id, "academicYearId": Uuid::new_v4(), "academicYearName": "2026/2027",
                "typeName": "Ganjil", "isActive": true
            }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.emp_id, "userId": ids.emp_user_id, "nip": "198501", "positions": ["Guru BK"] }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": ids.student_user_id, "name": "Ahmad Fauzi" },
                { "userId": ids.emp_user_id, "name": "Ustadzah Aisyah" }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "name": "MTs Persis 241 Al-Ikhlash", "nsm": "121232040123" }
        })))
        .mount(server)
        .await;
}

async fn send_get(
    app: &Router,
    uri: &str,
    bearer: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(Method::GET).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(req.body(Body::empty())?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

#[sqlx::test(migrations = "./migrations")]
async fn references_require_permission_and_proxy_all_resources(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let ids = RefTestIds::generate();
    mount_tokens(&server, &ids).await;
    mount_student_mocks(&server, &ids).await;
    mount_student_personal_data_mocks(&server, &ids).await;
    mount_hr_and_profile_mocks(&server, &ids).await;
    let app = make_app(pool, &server.uri())?;

    let (unauth, _) = send_get(&app, "/counseling-references/students", None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    for path_uri in [
        "/counseling-references/students?search=Ahmad",
        &format!("/counseling-references/students/{}/context", ids.student_id),
        "/counseling-references/semesters",
        "/counseling-references/classrooms",
        "/counseling-references/employees",
        "/counseling-references/school-profile",
    ] {
        let (forbidden, _) = send_get(&app, path_uri, Some("tok-other")).await?;
        assert_eq!(
            forbidden,
            StatusCode::FORBIDDEN,
            "expected 403 for {path_uri}"
        );
    }

    let (st_stu, stu_body) = send_get(
        &app,
        "/counseling-references/students?search=Ahmad&limit=100",
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(st_stu, StatusCode::OK);
    assert_eq!(
        stu_body["data"][0]["classroomId"],
        ids.classroom_id.to_string()
    );
    assert_eq!(stu_body["data"][0]["classroomName"], "VIII-A");
    assert!(stu_body["data"][1]["classroomId"].is_null());

    let (st_sem, sem_body) =
        send_get(&app, "/counseling-references/semesters", Some("tok-dash")).await?;
    assert_eq!(st_sem, StatusCode::OK);
    assert_eq!(sem_body["data"][0]["id"], ids.semester_id.to_string());

    let (st_cls, cls_body) =
        send_get(&app, "/counseling-references/classrooms", Some("tok-dash")).await?;
    assert_eq!(st_cls, StatusCode::OK);
    assert_eq!(cls_body["data"][0]["name"], "VIII-A");

    let (st_emp, emp_body) =
        send_get(&app, "/counseling-references/employees", Some("tok-dash")).await?;
    assert_eq!(st_emp, StatusCode::OK);
    assert_eq!(emp_body["data"][0]["fullName"], "Ustadzah Aisyah");

    let (st_sch, sch_body) = send_get(
        &app,
        "/counseling-references/school-profile",
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(st_sch, StatusCode::OK);
    assert_eq!(sch_body["data"]["name"], "MTs Persis 241 Al-Ikhlash");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn student_context_aggregates_personal_data_and_fails_closed_on_upstream_error(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let ids = RefTestIds::generate();
    mount_tokens(&server, &ids).await;
    mount_student_mocks(&server, &ids).await;
    mount_student_personal_data_mocks(&server, &ids).await;
    mount_hr_and_profile_mocks(&server, &ids).await;
    let app = make_app(pool, &server.uri())?;

    let (ok_st, body) = send_get(
        &app,
        &format!("/counseling-references/students/{}/context", ids.student_id),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(ok_st, StatusCode::OK);
    assert_eq!(body["data"]["studentId"], ids.student_id.to_string());
    assert_eq!(
        body["data"]["studentUserId"],
        ids.student_user_id.to_string()
    );
    assert_eq!(body["data"]["nis"], "241001");
    assert_eq!(body["data"]["fullName"], "Ahmad Fauzi");
    assert_eq!(body["data"]["classroomName"], "VIII-A");
    assert_eq!(body["data"]["fatherName"], "H. Abdullah");
    assert_eq!(body["data"]["motherName"], "Hj. Fatimah");
    assert_eq!(body["data"]["guardianName"], "Ustadz Hasan");

    let missing_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .and(body_json(json!({ "ids": [missing_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;
    let (not_found, _) = send_get(
        &app,
        &format!("/counseling-references/students/{missing_id}/context"),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(not_found, StatusCode::NOT_FOUND);

    server.reset().await;
    mount_tokens(&server, &ids).await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.student_id, "userId": ids.student_user_id, "nis": "241001" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/personal-data/by-ids"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&server)
        .await;
    let (upstream_err, _) = send_get(
        &app,
        &format!("/counseling-references/students/{}/context", ids.student_id),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(upstream_err, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}
