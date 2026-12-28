mod common;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_activities::{
    ActivitySessionCloser, ActivityStatus, AutoStatusReason, ExamActivitiesApi, SYSTEM_ACTOR_ID,
    advance_activity_statuses, advance_activity_statuses_with_closer, bulk_router,
    find_activities_by_ids, find_activity_by_id, router, update_activity_status_with_closer,
    update_status_if_cas, update_status_if_idle_cas,
};
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::auth::AuthenticatedUser;
use service_kit::cache::TtlCache;
use service_kit::error::{AppError, Refusal};
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::service_client::ServiceClient;
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tokio::sync::{Mutex, Semaphore};
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct NoopStorage;

#[async_trait]
impl ObjectStoragePort for NoopStorage {
    async fn put(&self, _key: &str, _bytes: Vec<u8>, _content_type: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _key: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

struct RecordingCloser {
    calls: Mutex<Vec<(Uuid, Uuid)>>,
    fail_next: AtomicBool,
}

impl RecordingCloser {
    fn new() -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            fail_next: AtomicBool::new(false),
        }
    }
}

#[async_trait]
impl ActivitySessionCloser for RecordingCloser {
    async fn close_activity_sessions(
        &self,
        activity_id: Uuid,
        actor_id: Uuid,
    ) -> Result<usize, AppError> {
        if self.fail_next.swap(false, Ordering::SeqCst) {
            return Err(AppError::internal("finalizer down"));
        }
        self.calls.lock().await.push((activity_id, actor_id));
        Ok(1)
    }
}

fn make_state(pool: PgPool, mock_uri: &str) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    Ok(ExamState {
        pool,
        tz: jakarta_tz(),
        access_code_secret: "secret-at-least-thirty-two-chars!!".to_owned(),
        allowed_origins: vec!["https://exam.example".to_owned()],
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
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage: Arc::new(NoopStorage),
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        employee: Arc::new(HttpEmployeeLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher: Arc::new(HttpScorePublisher::new(
            ServiceClient::new(http, "prov-123".to_owned(), Duration::from_secs(3)),
            mock_uri,
        )),
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    })
}

fn make_app(state: ExamState) -> Router {
    Router::new()
        .merge(router())
        .merge(bulk_router())
        .with_state(state)
}

fn ts(year: i16, month: i8, day: i8, hour: i8, min: i8) -> Timestamp {
    jiff::tz::TimeZone::UTC
        .to_timestamp(
            jiff::civil::Date::new(year, month, day)
                .unwrap_or(jiff::civil::Date::MIN)
                .at(hour, min, 0, 0),
        )
        .unwrap_or_else(|_| Timestamp::now())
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

async fn mount_audit_ok(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "message": "Success",
            "data": null
        })))
        .mount(server)
        .await;
}

async fn mount_semester(server: &MockServer, semester_id: Uuid, year_id: Uuid) {
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": semester_id, "academicYearId": year_id, "typeCode": "ODD" }
        })))
        .mount(server)
        .await;
}

async fn mount_issue_numbers(server: &MockServer, status: u16) {
    let resp = if status == 200 {
        ResponseTemplate::new(200).set_body_json(json!({
            "data": { "issued": 3, "skipped": [] }
        }))
    } else {
        ResponseTemplate::new(status)
    };
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/issue"))
        .respond_with(resp)
        .mount(server)
        .await;
}

async fn mount_academic_refs(
    server: &MockServer,
    year_id: Uuid,
    classrooms: Value,
    grades: Value,
    subjects: Value,
) {
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": classrooms })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{year_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": classrooms })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/grades/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": grades })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/subjects/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": subjects })))
        .mount(server)
        .await;
}

async fn mount_teacher_assignment(
    server: &MockServer,
    user_id: Uuid,
    emp_id: Uuid,
    semester_id: Uuid,
    assignments: Value,
) {
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{user_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "employeeId": emp_id }
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", emp_id.to_string()))
        .and(query_param("semesterId", semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": assignments })))
        .mount(server)
        .await;
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    payload: Option<&Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let body = if let Some(val) = payload {
        req = req.header(header::CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(body)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    Ok((status, parsed))
}

async fn audit_logs_sent(server: &MockServer) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let reqs = server
        .received_requests()
        .await
        .ok_or("missing wiremock requests")?;
    let mut out = Vec::new();
    for req in reqs {
        if req.url.path() == "/audit-logs" {
            out.push(serde_json::from_slice(&req.body)?);
        }
    }
    Ok(out)
}

async fn seed_package(
    pool: &PgPool,
    subject_id: Uuid,
    grade_id: Uuid,
    status: &str,
    created_by_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, 'Paket Test', $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(subject_id)
    .bind(grade_id)
    .bind(status)
    .bind(created_by_id)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn seed_event(
    pool: &PgPool,
    semester_id: Uuid,
    exam_type: &str,
    status: &str,
    starts_at: Timestamp,
    ends_at: Timestamp,
    created_by_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_events (id, semester_id, name, type, starts_at, ends_at, status, created_by_id)
         VALUES ($1, $2, 'Periode Ujian', $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(semester_id)
    .bind(exam_type)
    .bind(jiff_sqlx::Timestamp::from(starts_at))
    .bind(jiff_sqlx::Timestamp::from(ends_at))
    .bind(status)
    .bind(created_by_id)
    .execute(pool)
    .await?;
    Ok(id)
}

#[sqlx::test(migrations = "./migrations")]
async fn full_activity_crud_package_classrooms_policy_token_and_presets_flow(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let other_grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let room_7a = Uuid::new_v4();
    let room_7b = Uuid::new_v4();
    let room_8a = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &[
            "exam-schedules.read",
            "exam-schedules.manage",
            "exam-schedules.manage-all",
            "exam-events.read",
            "exam-events.manage",
            "exam-settings.manage",
        ],
    )
    .await;
    mount_identity(
        &server,
        "tok-reader",
        Uuid::new_v4(),
        &["exam-schedules.read"],
    )
    .await;
    mount_audit_ok(&server).await;
    mount_semester(&server, sem_id, year_id).await;
    mount_issue_numbers(&server, 200).await;
    mount_academic_refs(
        &server,
        year_id,
        json!([
            { "id": room_7a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" },
            { "id": room_7b, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII B" },
            { "id": room_8a, "gradeId": other_grade_id, "academicYearId": year_id, "code": "7A", "name": "VIII A" }
        ]),
        json!([{ "id": grade_id, "level": 7, "name": null }]),
        json!([{ "id": subject_id, "name": "Matematika" }]),
    )
    .await;

    let state = make_state(pool.clone(), &server.uri())?;
    let app = make_app(state);

    let pkg_approved = seed_package(&pool, subject_id, grade_id, "APPROVED", admin_id).await?;
    let pkg_draft = seed_package(&pool, subject_id, grade_id, "DRAFT", admin_id).await?;
    let ev_midterm = seed_event(
        &pool,
        sem_id,
        "MIDTERM",
        "ACTIVE",
        ts(2026, 11, 10, 0, 0),
        ts(2026, 11, 10, 8, 0),
        admin_id,
    )
    .await?;

    assert_eq!(
        send_json(&app, Method::GET, "/exam-activities", None, None)
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );

    let (status, presets_body) = send_json(
        &app,
        Method::GET,
        "/exam-policy-presets",
        Some("tok-reader"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let preset_types: Vec<&str> = presets_body["data"]
        .as_array()
        .ok_or("presets not array")?
        .iter()
        .filter_map(|v| v["type"].as_str())
        .collect();
    assert_eq!(
        preset_types,
        vec!["DAILY", "ASSIGNMENT", "MIDTERM", "FINAL"]
    );
    assert_eq!(presets_body["data"][0]["category"], "NON_EXAM");
    assert_eq!(presets_body["data"][2]["category"], "EXAM");

    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            "/exam-policy-presets/DAILY",
            Some("tok-reader"),
            Some(&json!({ "violationLimit": 5 })),
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let (status, bad_preset) = send_json(
        &app,
        Method::PATCH,
        "/exam-policy-presets/QUIZ",
        Some("tok-admin"),
        Some(&json!({ "violationLimit": 5 })),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_preset["code"], "UNKNOWN_EXAM_TYPE");

    let (status, updated_preset) = send_json(
        &app,
        Method::PATCH,
        "/exam-policy-presets/DAILY",
        Some("tok-admin"),
        Some(&json!({ "violationLimit": 5 })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated_preset["data"]["policy"]["violationLimit"], 5);
    assert_eq!(updated_preset["data"]["category"], "NON_EXAM");

    let (status, unapproved_err) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-admin"),
        Some(&json!({
            "semesterId": sem_id,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "packageId": pkg_draft,
            "type": "DAILY",
            "classroomIds": [room_7a],
            "tokenMode": "STATIC",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 90
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(unapproved_err["code"], "PACKAGE_NOT_APPROVED");

    let (status, created) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-admin"),
        Some(&json!({
            "semesterId": sem_id,
            "eventId": ev_midterm,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "type": "MIDTERM",
            "tokenMode": "ROTATING",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 90
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let act_id = created["data"]["id"].as_str().ok_or("missing id")?;
    assert_eq!(created["data"]["category"], "EXAM");
    assert_eq!(created["data"]["status"], "DRAFT");
    assert_eq!(created["data"]["packageId"], Value::Null);

    let (status, activate_err) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_id}"),
        Some("tok-admin"),
        Some(&json!({ "status": "ACTIVE" })),
    )
    .await?;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(activate_err["code"], "PACKAGE_REQUIRED");

    let (status, bad_room) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{act_id}/classrooms"),
        Some("tok-admin"),
        Some(&json!({ "classroomIds": [room_8a] })),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_room["code"], "CLASSROOM_NOT_IN_ACTIVITY_GRADE");

    let (status, assigned) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{act_id}/classrooms"),
        Some("tok-admin"),
        Some(&json!({ "classroomIds": [room_7a, room_7a] })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let named = &assigned["data"];
    assert_eq!(named["schedules"].as_array().map(Vec::len), Some(1));
    assert_eq!(named["subjectName"], "Matematika");
    assert_eq!(named["gradeName"], "7");
    assert_eq!(assigned["data"]["schedules"][0]["classroomName"], "VII A");

    let (status, attached) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{act_id}/package"),
        Some("tok-admin"),
        Some(&json!({ "packageId": pkg_approved, "classroomIds": [room_7a, room_7b] })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(attached["data"]["packageId"], pkg_approved.to_string());

    let pkg_status: String = sqlx::query_scalar("SELECT status FROM exam_packages WHERE id = $1")
        .bind(pkg_approved)
        .fetch_one(&pool)
        .await?;
    assert_eq!(pkg_status, "LOCKED");

    let (status, second_attach) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{act_id}/package"),
        Some("tok-admin"),
        Some(&json!({ "packageId": pkg_approved, "classroomIds": [room_7a] })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(second_attach["code"], "ACTIVITY_HAS_PACKAGE");

    let (status, detail) = send_json(
        &app,
        Method::GET,
        &format!("/exam-activities/{act_id}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        detail["data"]["schedules"].as_array().map(Vec::len),
        Some(2)
    );

    let (status, listed_exam) = send_json(
        &app,
        Method::GET,
        "/exam-activities?category=EXAM",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed_exam["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(listed_exam["data"][0]["subjectName"], "Matematika");
    assert_eq!(listed_exam["data"][0]["gradeName"], "7");

    let (status, auto_off) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_id}/auto-status"),
        Some("tok-admin"),
        Some(&json!({ "autoStatus": false })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(auto_off["data"]["autoStatus"], false);

    let (status, policy_ok) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_id}/policy"),
        Some("tok-admin"),
        Some(&json!({ "violationLimit": 4, "allowWeb": false })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(policy_ok["data"]["policy"]["violationLimit"], 4);
    assert_eq!(policy_ok["data"]["policy"]["allowWeb"], false);

    let (status, rotated) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{act_id}/token/rotate"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rotated["data"]["tokenRotation"], 1);

    let (status, active_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_id}"),
        Some("tok-admin"),
        Some(&json!({ "status": "ACTIVE" })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(active_body["data"]["status"], "ACTIVE");

    let (status, policy_conflict) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_id}/policy"),
        Some("tok-admin"),
        Some(&json!({ "violationLimit": 2 })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(policy_conflict["code"], "ACTIVITY_ACTIVE");

    let (status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_id}"),
        Some("tok-admin"),
        Some(&json!({ "status": "CLOSED", "type": "FINAL" })),
    )
    .await?;
    assert!(status.is_client_error());

    let (status, issued_resp) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{act_id}/participant-numbers/issue"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(issued_resp["data"]["issued"], true);

    let (status, offline_created) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-admin"),
        Some(&json!({
            "semesterId": sem_id,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "type": "DAILY",
            "tokenMode": "ROTATING",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 60,
            "deliveryMode": "OFFLINE",
            "offlineKind": "PRACTICAL",
            "maxScore": 40,
            "autoStatus": false
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let offline_id = offline_created["data"]["id"]
        .as_str()
        .ok_or("missing offline id")?;
    assert_eq!(offline_created["data"]["deliveryMode"], "OFFLINE");
    assert_eq!(offline_created["data"]["offlineKind"], "PRACTICAL");
    assert_eq!(offline_created["data"]["tokenMode"], "STATIC");
    assert_eq!(offline_created["data"]["maxScore"], 40.0);

    let (status, offline_pkg_err) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{offline_id}/package"),
        Some("tok-admin"),
        Some(&json!({ "packageId": pkg_approved, "classroomIds": [room_7a] })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(offline_pkg_err["code"], "OFFLINE_NO_PACKAGE");

    let (status, offline_rooms) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{offline_id}/classrooms"),
        Some("tok-admin"),
        Some(&json!({ "classroomIds": [room_7a, room_7b] })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        offline_rooms["data"]["schedules"].as_array().map(Vec::len),
        Some(2)
    );

    let local_actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM exam_activity_audit_logs WHERE activity_id = $1 ORDER BY at ASC, id ASC",
    )
    .bind(Uuid::parse_str(act_id)?)
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        local_actions,
        vec![
            "CREATE_ACTIVITY",
            "ATTACH_PACKAGE",
            "UPDATE_AUTO_STATUS",
            "UPDATE_POLICY",
            "ROTATE_TOKEN",
            "UPDATE_STATUS"
        ]
    );

    let mirrored = audit_logs_sent(&server).await?;
    let actions: Vec<&str> = mirrored
        .iter()
        .filter_map(|v| v["action"].as_str())
        .collect();
    assert_eq!(
        actions,
        vec![
            "exam-settings.update-policy-preset",
            "exam-schedules.update-policy",
            "exam-schedules.rotate-token",
            "exam-schedules.change-status"
        ]
    );
    for entry in &mirrored {
        assert_eq!(entry["userId"], admin_id.to_string());
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn teacher_scope_isolation_and_role_code_rejections(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let teacher_a_id = Uuid::new_v4();
    let teacher_b_id = Uuid::new_v4();
    let staff_id = Uuid::new_v4();
    let emp_a = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let room_7a = Uuid::new_v4();
    let room_7b = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &[
            "exam-schedules.read",
            "exam-schedules.manage",
            "exam-schedules.manage-all",
        ],
    )
    .await;
    mount_identity(
        &server,
        "tok-teacher-a",
        teacher_a_id,
        &["exam-schedules.read", "exam-schedules.manage"],
    )
    .await;
    mount_identity(
        &server,
        "tok-staff",
        staff_id,
        &[
            "exam-schedules.read",
            "exam-schedules.manage",
            "exam-events.read",
            "exam-events.manage",
        ],
    )
    .await;
    mount_audit_ok(&server).await;
    mount_semester(&server, sem_id, year_id).await;
    mount_issue_numbers(&server, 503).await;
    mount_academic_refs(
        &server,
        year_id,
        json!([
            { "id": room_7a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" },
            { "id": room_7b, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII B" }
        ]),
        json!([{ "id": grade_id, "level": 7, "name": "Kelas 7" }]),
        json!([{ "id": subject_id, "name": "Informatika" }]),
    )
    .await;
    mount_teacher_assignment(
        &server,
        teacher_a_id,
        emp_a,
        sem_id,
        json!([common::teaching_assignment(subject_id, room_7a, grade_id)]),
    )
    .await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let pkg = seed_package(&pool, subject_id, grade_id, "APPROVED", admin_id).await?;
    let ev_midterm = seed_event(
        &pool,
        sem_id,
        "MIDTERM",
        "ACTIVE",
        ts(2026, 11, 10, 0, 0),
        ts(2026, 11, 10, 6, 0),
        admin_id,
    )
    .await?;
    let ev_final = seed_event(
        &pool,
        sem_id,
        "FINAL",
        "ACTIVE",
        ts(2026, 11, 10, 0, 0),
        ts(2026, 11, 10, 6, 0),
        admin_id,
    )
    .await?;

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-staff"),
        Some(&json!({
            "semesterId": sem_id,
            "eventId": ev_final,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "type": "FINAL",
            "tokenMode": "ROTATING",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 90
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "FINAL_ADMIN_ONLY");

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-teacher-a"),
        Some(&json!({
            "semesterId": sem_id,
            "eventId": ev_midterm,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "type": "MIDTERM",
            "tokenMode": "ROTATING",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 90
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "EXAM_ADMIN_ONLY");

    let (status, staff_midterm) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-staff"),
        Some(&json!({
            "semesterId": sem_id,
            "eventId": ev_midterm,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "type": "MIDTERM",
            "tokenMode": "ROTATING",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 90
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let midterm_id = staff_midterm["data"]["id"]
        .as_str()
        .ok_or("missing midterm id")?;

    let (status, issue_down) = send_json(
        &app,
        Method::POST,
        &format!("/exam-activities/{midterm_id}/participant-numbers/issue"),
        Some("tok-staff"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(issue_down["data"]["issued"], false);

    let (status, act_a) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-teacher-a"),
        Some(&json!({
            "semesterId": sem_id,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "packageId": pkg,
            "type": "DAILY",
            "classroomIds": [room_7a],
            "tokenMode": "STATIC",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 60
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let act_a_id = act_a["data"]["id"].as_str().ok_or("missing act_a id")?;

    let act_b_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, grade_id, subject_id, package_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, created_by_id
         ) VALUES ($1, $2, $3, $4, $5, 'DAILY', 'STATIC',
            '{\"violationLimit\":3}'::jsonb, $6, $7, 60, $8)",
    )
    .bind(act_b_id)
    .bind(sem_id)
    .bind(grade_id)
    .bind(subject_id)
    .bind(pkg)
    .bind(jiff_sqlx::Timestamp::from(ts(2026, 11, 10, 1, 0)))
    .bind(jiff_sqlx::Timestamp::from(ts(2026, 11, 10, 3, 0)))
    .bind(teacher_b_id)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules (
            package_id, classroom_id, semester_id, starts_at, ends_at,
            duration_minutes, type, activity_id, created_by_id
         ) VALUES ($1, $2, $3, $4, $5, 60, 'DAILY', $6, $7)",
    )
    .bind(pkg)
    .bind(room_7b)
    .bind(sem_id)
    .bind(jiff_sqlx::Timestamp::from(ts(2026, 11, 10, 1, 0)))
    .bind(jiff_sqlx::Timestamp::from(ts(2026, 11, 10, 3, 0)))
    .bind(act_b_id)
    .bind(teacher_b_id)
    .execute(&pool)
    .await?;

    let (status, teacher_list) = send_json(
        &app,
        Method::GET,
        "/exam-activities",
        Some("tok-teacher-a"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let ids: Vec<&str> = teacher_list["data"]
        .as_array()
        .ok_or("list not array")?
        .iter()
        .filter_map(|v| v["id"].as_str())
        .collect();
    assert_eq!(ids, vec![act_a_id]);

    let (status, err_b) = send_json(
        &app,
        Method::GET,
        &format!("/exam-activities/{act_b_id}"),
        Some("tok-teacher-a"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(err_b["code"], "SCHEDULE_FORBIDDEN");

    let (status, err_close) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_b_id}"),
        Some("tok-teacher-a"),
        Some(&json!({ "status": "CLOSED" })),
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(err_close["code"], "SCHEDULE_FORBIDDEN");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn readiness_reports_all_seven_checks_on_jakarta_day(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let room_7a = Uuid::new_v4();
    let room_7b = Uuid::new_v4();
    let s1 = Uuid::new_v4();
    let s2 = Uuid::new_v4();
    let s3 = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &["exam-schedules.read", "exam-schedules.manage-all"],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_academic_refs(
        &server,
        year_id,
        json!([
            { "id": room_7a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" },
            { "id": room_7b, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII B" }
        ]),
        json!([{ "id": grade_id, "level": 7, "name": "Kelas 7" }]),
        json!([{ "id": subject_id, "name": "Informatika" }]),
    )
    .await;

    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{room_7a}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": Uuid::new_v4(), "studentId": s1, "classroomId": room_7a, "semesterId": sem_id },
                { "id": Uuid::new_v4(), "studentId": s2, "classroomId": room_7a, "semesterId": sem_id }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{room_7b}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": Uuid::new_v4(), "studentId": s3, "classroomId": room_7b, "semesterId": sem_id }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "studentId": s1, "number": "01-001" },
                { "studentId": s2, "number": "01-002" }
            ]
        })))
        .mount(&server)
        .await;

    let pkg = seed_package(&pool, subject_id, grade_id, "LOCKED", admin_id).await?;
    let event_id = seed_event(
        &pool,
        sem_id,
        "MIDTERM",
        "ACTIVE",
        ts(2026, 11, 9, 17, 0),
        ts(2026, 11, 11, 17, 0),
        admin_id,
    )
    .await?;

    let exam_room_1 = Uuid::new_v4();
    let exam_room_2 = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_rooms (id, event_id, code, name, capacity, technician_user_id)
         VALUES ($1, $3, 'R1', 'Ruang 1', 20, $4), ($2, $3, 'R2', 'Ruang 2', 20, NULL)",
    )
    .bind(exam_room_1)
    .bind(exam_room_2)
    .bind(event_id)
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO exam_room_seats (room_id, event_id, student_id, classroom_id, seat_number)
         VALUES ($1, $3, $4, $6, 1), ($2, $3, $5, $6, 1)",
    )
    .bind(exam_room_1)
    .bind(exam_room_2)
    .bind(event_id)
    .bind(s1)
    .bind(s2)
    .bind(room_7a)
    .execute(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO exam_room_supervisors (room_id, starts_at, ends_at, scheduled_user_id)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(exam_room_1)
    .bind(jiff_sqlx::Timestamp::from(ts(2026, 11, 9, 16, 0)))
    .bind(jiff_sqlx::Timestamp::from(ts(2026, 11, 10, 18, 0)))
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;

    let act_day = Uuid::new_v4();
    let act_next_day = Uuid::new_v4();
    let act_offline = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, event_id, grade_id, subject_id, package_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, delivery_mode, offline_kind, created_by_id
         ) VALUES
         ($1, $4, $5, $6, $7, $8, 'MIDTERM', 'ROTATING',
            '{\"lateToleranceMinutes\":25}'::jsonb, '2026-11-09T17:00:00Z', '2026-11-09T19:00:00Z', 90, 'ONLINE', NULL, $9),
         ($2, $4, $5, $6, $7, $8, 'MIDTERM', 'ROTATING',
            '{}'::jsonb, '2026-11-10T17:00:00Z', '2026-11-10T19:00:00Z', 90, 'ONLINE', NULL, $9),
         ($3, $4, NULL, $6, $7, NULL, 'DAILY', 'STATIC',
            '{}'::jsonb, '2026-11-10T16:59:59.999Z', '2026-11-10T18:00:00Z', 60, 'OFFLINE', 'WRITTEN', $9)",
    )
    .bind(act_day)
    .bind(act_next_day)
    .bind(act_offline)
    .bind(sem_id)
    .bind(event_id)
    .bind(grade_id)
    .bind(subject_id)
    .bind(pkg)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO exam_schedules (
            package_id, classroom_id, semester_id, event_id, starts_at, ends_at,
            duration_minutes, type, activity_id, created_by_id
         ) VALUES ($1, $2, $3, $4, '2026-11-09T17:00:00Z', '2026-11-09T19:00:00Z', 90, 'MIDTERM', $5, $6)",
    )
    .bind(pkg)
    .bind(room_7a)
    .bind(sem_id)
    .bind(event_id)
    .bind(act_day)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let app = make_app(make_state(pool, &server.uri())?);

    let (status, bad_date) = send_json(
        &app,
        Method::GET,
        "/exam-activities/readiness?date=2026-02-29",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_date["code"], "INVALID_DATE");

    let (status, resp) = send_json(
        &app,
        Method::GET,
        "/exam-activities/readiness?date=2026-11-10",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let rows = resp["data"].as_array().ok_or("readiness not array")?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["activityId"], act_day.to_string());
    assert_eq!(rows[1]["activityId"], act_offline.to_string());

    let checks: HashMap<&str, (&Value, &Value)> = rows[0]["checks"]
        .as_array()
        .ok_or("checks not array")?
        .iter()
        .filter_map(|c| Some((c["key"].as_str()?, (&c["ok"], &c["detail"]))))
        .collect();
    assert_eq!(checks.len(), 7);
    assert_eq!(checks["PACKAGE"].0, &json!(true));
    assert_eq!(checks["SCHEDULES"].0, &json!(false));
    assert_eq!(
        checks["SCHEDULES"].1,
        &json!(Refusal::new("CLASSROOMS_UNSCHEDULED").with("count", 1))
    );
    assert_eq!(checks["SEATS"].0, &json!(false));
    assert_eq!(
        checks["SEATS"].1,
        &json!(Refusal::new("STUDENTS_WITHOUT_SEAT").with("count", 1))
    );
    assert_eq!(checks["NUMBERS"].0, &json!(true));
    assert_eq!(checks["SUPERVISORS"].0, &json!(false));
    assert_eq!(
        checks["SUPERVISORS"].1,
        &json!(Refusal::new("ROOMS_WITHOUT_SUPERVISOR").with("rooms", ["Ruang 2"]))
    );
    assert_eq!(checks["TECHNICIANS"].0, &json!(false));
    assert_eq!(
        checks["TECHNICIANS"].1,
        &json!(Refusal::new("ROOMS_WITHOUT_TECHNICIAN").with("rooms", ["Ruang 2"]))
    );
    assert_eq!(checks["LATE_TOLERANCE"].0, &json!(true));
    assert_eq!(
        checks["LATE_TOLERANCE"].1,
        &json!(Refusal::new("LATE_TOLERANCE").with("minutes", 25))
    );

    let offline_keys: Vec<&str> = rows[1]["checks"]
        .as_array()
        .ok_or("offline checks not array")?
        .iter()
        .filter_map(|c| c["key"].as_str())
        .collect();
    assert_eq!(offline_keys, vec!["SCHEDULES", "LATE_TOLERANCE"]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn advance_status_cas_race_regular_sessions_and_audit_mirror(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    mount_audit_ok(&server).await;

    let state = make_state(pool.clone(), &server.uri())?;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let room_id = Uuid::new_v4();
    let pkg_ok = seed_package(&pool, subject_id, grade_id, "APPROVED", admin_id).await?;
    let pkg_draft = seed_package(&pool, subject_id, grade_id, "DRAFT", admin_id).await?;

    let act_open = Uuid::new_v4();
    let act_blocked = Uuid::new_v4();
    let act_active_busy = Uuid::new_v4();
    let act_active_free = Uuid::new_v4();
    let act_offline_close = Uuid::new_v4();
    let act_corrupt = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, grade_id, subject_id, package_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, delivery_mode, offline_kind, status, created_by_id
         ) VALUES
         ($1, $7, $8, $9, $10, 'DAILY', 'ROTATING', '{\"autoOpenLeadMinutes\":5,\"autoCloseGraceMinutes\":15}'::jsonb,
            '2026-11-10T01:00:00Z', '2026-11-10T03:00:00Z', 90, 'ONLINE', NULL, 'SCHEDULED', $12),
         ($2, $7, $8, $9, $11, 'DAILY', 'ROTATING', '{\"autoOpenLeadMinutes\":5,\"autoCloseGraceMinutes\":15}'::jsonb,
            '2026-11-10T01:00:00Z', '2026-11-10T03:00:00Z', 90, 'ONLINE', NULL, 'SCHEDULED', $12),
         ($3, $7, $8, $9, $10, 'DAILY', 'ROTATING', '{\"autoOpenLeadMinutes\":5,\"autoCloseGraceMinutes\":15}'::jsonb,
            '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z', 30, 'ONLINE', NULL, 'ACTIVE', $12),
         ($4, $7, $8, $9, $10, 'DAILY', 'ROTATING', '{\"autoOpenLeadMinutes\":5,\"autoCloseGraceMinutes\":15}'::jsonb,
            '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z', 30, 'ONLINE', NULL, 'ACTIVE', $12),
         ($5, $7, $8, $9, NULL, 'DAILY', 'STATIC', '{\"autoOpenLeadMinutes\":5,\"autoCloseGraceMinutes\":15}'::jsonb,
            '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z', 30, 'OFFLINE', 'WRITTEN', 'SCHEDULED', $12),
         ($6, $7, $8, $9, $10, 'DAILY', 'ROTATING', '{\"gapRecordedMs\":600000,\"gapTokenMs\":30000}'::jsonb,
            '2026-11-10T01:00:00Z', '2026-11-10T03:00:00Z', 90, 'ONLINE', NULL, 'SCHEDULED', $12)",
    )
    .bind(act_open)
    .bind(act_blocked)
    .bind(act_active_busy)
    .bind(act_active_free)
    .bind(act_offline_close)
    .bind(act_corrupt)
    .bind(sem_id)
    .bind(grade_id)
    .bind(subject_id)
    .bind(pkg_ok)
    .bind(pkg_draft)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let sched_busy = Uuid::new_v4();
    let sched_free_reg = Uuid::new_v4();
    let sched_free_makeup = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_schedules (
            id, package_id, classroom_id, semester_id, starts_at, ends_at,
            duration_minutes, type, kind, makeup_of_id, activity_id, created_by_id
         ) VALUES
         ($1, $4, $5, $6, '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z', 30, 'DAILY', 'REGULAR', NULL, $7, $9),
         ($2, $4, $5, $6, '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z', 30, 'DAILY', 'REGULAR', NULL, $8, $9),
         ($3, $4, $5, $6, '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z', 30, 'DAILY', 'MAKEUP', $2, $8, $9)",
    )
    .bind(sched_busy)
    .bind(sched_free_reg)
    .bind(sched_free_makeup)
    .bind(pkg_ok)
    .bind(room_id)
    .bind(sem_id)
    .bind(act_active_busy)
    .bind(act_active_free)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let now = ts(2026, 11, 10, 0, 55);
    sqlx::query(
        "INSERT INTO exam_sessions (
            schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at, status
         ) VALUES
         ($1, $3, $4, 'seed1', $5, $6, $6, 'IN_PROGRESS'),
         ($2, $3, $4, 'seed2', $5, $6, $6, 'IN_PROGRESS')",
    )
    .bind(sched_busy)
    .bind(sched_free_makeup)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(40)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(10)))
    .execute(&pool)
    .await?;

    let closer = RecordingCloser::new();
    let (r1, r2) = tokio::join!(
        advance_activity_statuses_with_closer(&state, now, &closer),
        advance_activity_statuses_with_closer(&state, now, &closer)
    );
    let r1 = r1?;
    let r2 = r2?;

    let mut opened = [r1.opened, r2.opened].concat();
    opened.sort();
    assert_eq!(opened, vec![act_open]);

    let mut closed = [r1.closed, r2.closed].concat();
    closed.sort();
    let mut expected_closed = vec![act_active_free, act_offline_close];
    expected_closed.sort();
    assert_eq!(closed, expected_closed);

    assert!(r1.blocked.contains(&act_blocked) || r2.blocked.contains(&act_blocked));

    let busy_status: String =
        sqlx::query_scalar("SELECT status FROM exam_activities WHERE id = $1")
            .bind(act_active_busy)
            .fetch_one(&pool)
            .await?;
    assert_eq!(busy_status, "ACTIVE");

    let closer_calls = closer.calls.lock().await.clone();
    assert_eq!(closer_calls, vec![(act_active_free, SYSTEM_ACTOR_ID)]);

    let auto_logs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_activity_audit_logs WHERE action = 'AUTO_STATUS' AND actor_id = $1",
    )
    .bind(SYSTEM_ACTOR_ID)
    .fetch_one(&pool)
    .await?;
    assert_eq!(auto_logs, 3);

    let mirrored = audit_logs_sent(&server).await?;
    assert_eq!(mirrored.len(), 3);
    for entry in &mirrored {
        assert_eq!(entry["action"], "exam-schedules.change-status");
        assert_eq!(entry["userId"], Value::Null);
    }

    let cas_manual_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, grade_id, subject_id, package_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, auto_status, status, created_by_id
         ) VALUES ($1, $2, $3, $4, $5, 'DAILY', 'ROTATING', '{}'::jsonb, $6, $7, 60, FALSE, 'SCHEDULED', $8)",
    )
    .bind(cas_manual_id)
    .bind(sem_id)
    .bind(grade_id)
    .bind(subject_id)
    .bind(pkg_ok)
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(2)))
    .bind(admin_id)
    .execute(&pool)
    .await?;
    let cas_blocked = update_status_if_cas(
        &pool,
        cas_manual_id,
        ActivityStatus::Scheduled,
        ActivityStatus::Active,
        SYSTEM_ACTOR_ID,
        AutoStatusReason::AutoOpen,
    )
    .await?;
    assert!(!cas_blocked);

    let admin_user = AuthenticatedUser {
        user_id: admin_id.to_string(),
        username: "admin@mts241".to_owned(),
        session_id: "s1".to_owned(),
        roles: Vec::new(),
        permissions: vec![
            "exam-schedules.manage".to_owned(),
            "exam-schedules.manage-all".to_owned(),
        ],
    };
    closer.fail_next.store(true, Ordering::SeqCst);
    assert!(
        update_activity_status_with_closer(
            &state,
            &admin_user,
            act_active_busy,
            ActivityStatus::Closed,
            &closer
        )
        .await
        .is_err()
    );
    let still_active: String =
        sqlx::query_scalar("SELECT status FROM exam_activities WHERE id = $1")
            .bind(act_active_busy)
            .fetch_one(&pool)
            .await?;
    assert_eq!(still_active, "ACTIVE");

    let closed_manual = update_activity_status_with_closer(
        &state,
        &admin_user,
        act_active_busy,
        ActivityStatus::Closed,
        &closer,
    )
    .await?;
    assert_eq!(closed_manual.status, ActivityStatus::Closed);
    assert_eq!(
        closer.calls.lock().await.last().copied(),
        Some((act_active_busy, admin_id))
    );

    let noop_res = advance_activity_statuses(&state, now).await?;
    assert_eq!(noop_res.opened, Vec::<Uuid>::new());
    assert_eq!(noop_res.closed, Vec::<Uuid>::new());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_assign_and_attach_dedupes_schedules_and_preset_preserves_active_snapshot(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let room_b = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &[
            "exam-schedules.read",
            "exam-schedules.manage",
            "exam-schedules.manage-all",
            "exam-settings.manage",
        ],
    )
    .await;
    mount_identity(
        &server,
        "tok-teacher",
        teacher_id,
        &["exam-schedules.read", "exam-schedules.manage"],
    )
    .await;
    mount_audit_ok(&server).await;
    mount_semester(&server, sem_id, year_id).await;
    mount_issue_numbers(&server, 200).await;
    mount_academic_refs(
        &server,
        year_id,
        json!([
            { "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" },
            { "id": room_b, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII B" }
        ]),
        json!([{ "id": grade_id, "level": 7, "name": "Kelas 7" }]),
        json!([{ "id": subject_id, "name": "IPA" }]),
    )
    .await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let pkg = seed_package(&pool, subject_id, grade_id, "APPROVED", admin_id).await?;

    let (status, created) = send_json(
        &app,
        Method::POST,
        "/exam-activities",
        Some("tok-admin"),
        Some(&json!({
            "semesterId": sem_id,
            "gradeId": grade_id,
            "subjectId": subject_id,
            "type": "DAILY",
            "tokenMode": "STATIC",
            "startsAt": "2026-11-10T01:00:00Z",
            "endsAt": "2026-11-10T03:00:00Z",
            "durationMinutes": 60
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let act_id = Uuid::parse_str(created["data"]["id"].as_str().ok_or("missing id")?)?;

    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            &format!("/exam-activities/{act_id}/policy"),
            Some("tok-teacher"),
            Some(&json!({ "violationLimit": 4 })),
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-activities/{act_id}/token/rotate"),
            Some("tok-teacher"),
            None,
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-activities/{act_id}/participant-numbers/issue"),
            Some("tok-teacher"),
            None,
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let assign_url = format!("/exam-activities/{act_id}/classrooms");
    let attach_url = format!("/exam-activities/{act_id}/package");
    let assign_payload = json!({ "classroomIds": [room_a, room_b] });
    let attach_payload = json!({ "packageId": pkg, "classroomIds": [room_a, room_b] });
    let (a1, a2, a3, a4, att) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            &assign_url,
            Some("tok-admin"),
            Some(&assign_payload),
        ),
        send_json(
            &app,
            Method::POST,
            &assign_url,
            Some("tok-admin"),
            Some(&assign_payload),
        ),
        send_json(
            &app,
            Method::POST,
            &assign_url,
            Some("tok-admin"),
            Some(&assign_payload),
        ),
        send_json(
            &app,
            Method::POST,
            &assign_url,
            Some("tok-admin"),
            Some(&assign_payload),
        ),
        send_json(
            &app,
            Method::POST,
            &attach_url,
            Some("tok-admin"),
            Some(&attach_payload),
        ),
    );
    assert_eq!(a1?.0, StatusCode::OK);
    assert_eq!(a2?.0, StatusCode::OK);
    assert_eq!(a3?.0, StatusCode::OK);
    assert_eq!(a4?.0, StatusCode::OK);
    assert_eq!(att?.0, StatusCode::OK);

    let sched_rows: Vec<(Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT classroom_id, package_id FROM exam_schedules
         WHERE activity_id = $1 AND kind = 'REGULAR'",
    )
    .bind(act_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(sched_rows.len(), 2);
    assert!(sched_rows.iter().all(|(_, p)| *p == Some(pkg)));

    let (status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{act_id}"),
        Some("tok-admin"),
        Some(&json!({ "status": "ACTIVE" })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json(
        &app,
        Method::PATCH,
        "/exam-policy-presets/DAILY",
        Some("tok-admin"),
        Some(&json!({ "violationLimit": 9 })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);

    let loaded = find_activity_by_id(&pool, act_id)
        .await?
        .ok_or("activity missing")?;
    assert_eq!(loaded.policy.violation_limit, 3);
    let batch = find_activities_by_ids(&pool, &[act_id, act_id]).await?;
    assert_eq!(batch.len(), 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn readiness_handles_numbers_outage_event_filter_and_package_states(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let student_id = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &["exam-schedules.read", "exam-schedules.manage-all"],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_academic_refs(
        &server,
        year_id,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
        json!([{ "id": grade_id, "level": 7, "name": "Kelas 7" }]),
        json!([{ "id": subject_id, "name": "IPS" }]),
    )
    .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{room_a}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": Uuid::new_v4(), "studentId": student_id, "classroomId": room_a, "semesterId": sem_id }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let pkg_draft = seed_package(&pool, subject_id, grade_id, "DRAFT", admin_id).await?;
    let event_1 = seed_event(
        &pool,
        sem_id,
        "MIDTERM",
        "ACTIVE",
        ts(2026, 11, 10, 0, 0),
        ts(2026, 11, 10, 8, 0),
        admin_id,
    )
    .await?;
    let exam_room = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_rooms (id, event_id, code, name, capacity, technician_user_id)
         VALUES ($1, $2, 'R1', 'Ruang 1', 20, $3)",
    )
    .bind(exam_room)
    .bind(event_1)
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_room_seats (room_id, event_id, student_id, classroom_id, seat_number)
         VALUES ($1, $2, $3, $4, 1)",
    )
    .bind(exam_room)
    .bind(event_1)
    .bind(student_id)
    .bind(room_a)
    .execute(&pool)
    .await?;

    let act_no_pkg = Uuid::new_v4();
    let act_draft_pkg = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, event_id, grade_id, subject_id, package_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, created_by_id
         ) VALUES
         ($1, $3, $4, $5, $6, NULL, 'MIDTERM', 'ROTATING', '{}'::jsonb, '2026-11-10T01:00:00Z', '2026-11-10T03:00:00Z', 60, $8),
         ($2, $3, NULL, $5, $6, $7, 'DAILY', 'STATIC', '{}'::jsonb, '2026-11-10T02:00:00Z', '2026-11-10T04:00:00Z', 60, $8)",
    )
    .bind(act_no_pkg)
    .bind(act_draft_pkg)
    .bind(sem_id)
    .bind(event_1)
    .bind(grade_id)
    .bind(subject_id)
    .bind(pkg_draft)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let app = make_app(make_state(pool, &server.uri())?);
    let (status, scoped) = send_json(
        &app,
        Method::GET,
        &format!("/exam-activities/readiness?date=2026-11-10&eventId={event_1}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let rows = scoped["data"].as_array().ok_or("not array")?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["activityId"], act_no_pkg.to_string());
    let checks: HashMap<&str, (&Value, &Value)> = rows[0]["checks"]
        .as_array()
        .ok_or("not array")?
        .iter()
        .filter_map(|c| Some((c["key"].as_str()?, (&c["ok"], &c["detail"]))))
        .collect();
    assert_eq!(checks["PACKAGE"].0, &json!(false));
    assert_eq!(checks["PACKAGE"].1, &json!(Refusal::new("PACKAGE_MISSING")));
    assert_eq!(checks["NUMBERS"].0, &json!(false));
    assert_eq!(
        checks["NUMBERS"].1,
        &json!(Refusal::new("PARTICIPANT_NUMBERS_UNAVAILABLE"))
    );

    let (status, all) = send_json(
        &app,
        Method::GET,
        "/exam-activities/readiness?date=2026-11-10",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let all_rows = all["data"].as_array().ok_or("not array")?;
    assert_eq!(all_rows.len(), 2);
    assert_eq!(
        all_rows[1]["checks"][0]["detail"]["code"],
        "PACKAGE_NOT_APPROVED"
    );
    Ok(())
}

async fn wait_for_blocked_lock(pool: &PgPool, table: &str, min_waiters: i64) -> TestResult {
    let pattern = format!("%{table}%");
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pg_stat_activity
             WHERE datname = current_database()
               AND wait_event_type = 'Lock'
               AND wait_event IN ('transactionid', 'tuple')
               AND query LIKE $1",
        )
        .bind(&pattern)
        .fetch_one(pool)
        .await?;
        if waiting >= min_waiters {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    Err(format!("timed out waiting for {min_waiters} waiters on {table}").into())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_policy_and_preset_patches_preserve_both_fields_without_lost_update(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &[
            "exam-schedules.manage",
            "exam-schedules.manage-all",
            "exam-settings.manage",
        ],
    )
    .await;
    mount_audit_ok(&server).await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let act_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, grade_id, subject_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, status, created_by_id
         ) VALUES (
            $1, $2, $3, $4, 'DAILY', 'STATIC',
            '{\"violationLimit\":3,\"gapRecordedMs\":60000,\"gapTokenMs\":300000,\"allowWeb\":true}'::jsonb,
            '2026-11-10T01:00:00Z', '2026-11-10T03:00:00Z', 60, 'SCHEDULED', $5
         )",
    )
    .bind(act_id)
    .bind(sem_id)
    .bind(grade_id)
    .bind(subject_id)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let policy_url = format!("/exam-activities/{act_id}/policy");
    let mut tx_hold = pool.begin().await?;
    sqlx::query("SELECT id FROM exam_activities WHERE id = $1 FOR UPDATE")
        .bind(act_id)
        .fetch_one(&mut *tx_hold)
        .await?;

    let p1 = json!({ "violationLimit": 7 });
    let p2 = json!({ "allowWeb": false });
    let f1 = tokio::spawn({
        let app = app.clone();
        let url = policy_url.clone();
        async move {
            send_json(&app, Method::PATCH, &url, Some("tok-admin"), Some(&p1))
                .await
                .map(|(s, _)| s)
                .map_err(|e| e.to_string())
        }
    });
    let f2 = tokio::spawn({
        let app = app.clone();
        let url = policy_url.clone();
        async move {
            send_json(&app, Method::PATCH, &url, Some("tok-admin"), Some(&p2))
                .await
                .map(|(s, _)| s)
                .map_err(|e| e.to_string())
        }
    });
    wait_for_blocked_lock(&pool, "exam_activities", 2).await?;
    tx_hold.commit().await?;
    assert_eq!(f1.await??, StatusCode::OK);
    assert_eq!(f2.await??, StatusCode::OK);

    let merged = find_activity_by_id(&pool, act_id)
        .await?
        .ok_or("missing activity")?;
    assert_eq!(merged.policy.violation_limit, 7);
    assert!(!merged.policy.allow_web);

    let mut tx_gap = pool.begin().await?;
    sqlx::query(
        "UPDATE exam_activities
         SET policy = jsonb_set(jsonb_set(policy, '{gapRecordedMs}', '400000'), '{gapTokenMs}', '500000')
         WHERE id = $1",
    )
    .bind(act_id)
    .execute(&mut *tx_gap)
    .await?;
    let bad_gap = json!({ "gapTokenMs": 120_000 });
    let f_gap = tokio::spawn({
        let app = app.clone();
        let url = policy_url.clone();
        async move {
            send_json(&app, Method::PATCH, &url, Some("tok-admin"), Some(&bad_gap))
                .await
                .map(|(s, _)| s)
                .map_err(|e| e.to_string())
        }
    });
    wait_for_blocked_lock(&pool, "exam_activities", 1).await?;
    tx_gap.commit().await?;
    assert_eq!(f_gap.await??, StatusCode::BAD_REQUEST);

    let mut tx_preset = pool.begin().await?;
    sqlx::query("SELECT id FROM exam_policy_presets WHERE type = 'DAILY' FOR UPDATE")
        .fetch_one(&mut *tx_preset)
        .await?;
    let pr1 = json!({ "violationLimit": 8 });
    let pr2 = json!({ "shuffleChoices": false });
    let fp1 = tokio::spawn({
        let app = app.clone();
        async move {
            send_json(
                &app,
                Method::PATCH,
                "/exam-policy-presets/DAILY",
                Some("tok-admin"),
                Some(&pr1),
            )
            .await
            .map(|(s, _)| s)
            .map_err(|e| e.to_string())
        }
    });
    let fp2 = tokio::spawn({
        let app = app.clone();
        async move {
            send_json(
                &app,
                Method::PATCH,
                "/exam-policy-presets/DAILY",
                Some("tok-admin"),
                Some(&pr2),
            )
            .await
            .map(|(s, _)| s)
            .map_err(|e| e.to_string())
        }
    });
    wait_for_blocked_lock(&pool, "exam_policy_presets", 2).await?;
    tx_preset.commit().await?;
    assert_eq!(fp1.await??, StatusCode::OK);
    assert_eq!(fp2.await??, StatusCode::OK);

    let (status, presets) = send_json(
        &app,
        Method::GET,
        "/exam-policy-presets",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(presets["data"][0]["policy"]["violationLimit"], 8);
    assert_eq!(presets["data"][0]["policy"]["shuffleChoices"], false);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn manual_close_calls_session_closer_after_concurrent_scheduled_to_active_flip(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    mount_audit_ok(&server).await;

    let state = make_state(pool.clone(), &server.uri())?;
    let admin_id = Uuid::new_v4();
    let act_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, grade_id, subject_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, status, created_by_id
         ) VALUES (
            $1, $2, $3, $4, 'DAILY', 'STATIC', '{}'::jsonb,
            '2026-11-10T01:00:00Z', '2026-11-10T03:00:00Z', 60, 'SCHEDULED', $5
         )",
    )
    .bind(act_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let mut tx_flip = pool.begin().await?;
    sqlx::query("UPDATE exam_activities SET status = 'ACTIVE' WHERE id = $1")
        .bind(act_id)
        .execute(&mut *tx_flip)
        .await?;

    let closer = Arc::new(RecordingCloser::new());
    let admin_user = AuthenticatedUser {
        user_id: admin_id.to_string(),
        username: "admin@mts241".to_owned(),
        session_id: "s1".to_owned(),
        roles: Vec::new(),
        permissions: vec![
            "exam-schedules.manage".to_owned(),
            "exam-schedules.manage-all".to_owned(),
        ],
    };
    let close_task = tokio::spawn({
        let state = state.clone();
        let closer = Arc::clone(&closer);
        async move {
            update_activity_status_with_closer(
                &state,
                &admin_user,
                act_id,
                ActivityStatus::Closed,
                closer.as_ref(),
            )
            .await
        }
    });

    wait_for_blocked_lock(&pool, "exam_activities", 1).await?;
    tx_flip.commit().await?;

    let updated = close_task.await??;
    assert_eq!(updated.status, ActivityStatus::Closed);
    let calls = closer.calls.lock().await.clone();
    assert_eq!(calls, vec![(act_id, admin_id)]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn guarded_cas_update_refuses_close_when_regular_in_progress_session_exists(
    pool: PgPool,
) -> TestResult {
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let pkg = seed_package(&pool, subject_id, grade_id, "LOCKED", admin_id).await?;
    let act_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities (
            id, semester_id, grade_id, subject_id, package_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, status, auto_status, created_by_id
         ) VALUES (
            $1, $2, $3, $4, $5, 'DAILY', 'ROTATING', '{}'::jsonb,
            '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z', 30, 'ACTIVE', TRUE, $6
         )",
    )
    .bind(act_id)
    .bind(sem_id)
    .bind(grade_id)
    .bind(subject_id)
    .bind(pkg)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let sched_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_schedules (
            id, package_id, classroom_id, semester_id, starts_at, ends_at,
            duration_minutes, type, kind, activity_id, created_by_id
         ) VALUES (
            $1, $2, $3, $4, '2026-11-10T00:00:00Z', '2026-11-10T00:30:00Z',
            30, 'DAILY', 'REGULAR', $5, $6
         )",
    )
    .bind(sched_id)
    .bind(pkg)
    .bind(Uuid::new_v4())
    .bind(sem_id)
    .bind(act_id)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let session_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_sessions (
            id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at, status
         ) VALUES (
            $1, $2, $3, $4, 'seed-cas', '2026-11-10T00:00:00Z',
            '2026-11-10T00:30:00Z', '2026-11-10T00:40:00Z', 'IN_PROGRESS'
         )",
    )
    .bind(session_id)
    .bind(sched_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;

    let blocked = update_status_if_idle_cas(
        &pool,
        act_id,
        ActivityStatus::Active,
        ActivityStatus::Closed,
        SYSTEM_ACTOR_ID,
        AutoStatusReason::AutoClose,
    )
    .await?;
    assert!(!blocked);
    let status_after: String =
        sqlx::query_scalar("SELECT status FROM exam_activities WHERE id = $1")
            .bind(act_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(status_after, "ACTIVE");
    let logs_before: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_activity_audit_logs WHERE activity_id = $1 AND action = 'AUTO_STATUS'",
    )
    .bind(act_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(logs_before, 0);

    sqlx::query("UPDATE exam_sessions SET status = 'SUBMITTED' WHERE id = $1")
        .bind(session_id)
        .execute(&pool)
        .await?;

    let closed = update_status_if_idle_cas(
        &pool,
        act_id,
        ActivityStatus::Active,
        ActivityStatus::Closed,
        SYSTEM_ACTOR_ID,
        AutoStatusReason::AutoClose,
    )
    .await?;
    assert!(closed);
    let logs_after: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_activity_audit_logs WHERE activity_id = $1 AND action = 'AUTO_STATUS'",
    )
    .bind(act_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(logs_after, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn readiness_skips_student_service_for_non_event_activities(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &["exam-schedules.read", "exam-schedules.manage-all"],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_academic_refs(
        &server,
        year_id,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
        json!([{ "id": grade_id, "level": 7, "name": "Kelas 7" }]),
        json!([{ "id": subject_id, "name": "Bahasa" }]),
    )
    .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{room_a}")))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let pkg = seed_package(&pool, subject_id, grade_id, "APPROVED", admin_id).await?;
    sqlx::query(
        "INSERT INTO exam_activities (
            semester_id, event_id, grade_id, subject_id, package_id, type, token_mode,
            policy, starts_at, ends_at, duration_minutes, delivery_mode, offline_kind, created_by_id
         ) VALUES
         ($1, NULL, $2, $3, $4, 'DAILY', 'STATIC', '{}'::jsonb,
            '2026-11-10T01:00:00Z', '2026-11-10T02:00:00Z', 60, 'ONLINE', NULL, $5),
         ($1, NULL, $2, $3, NULL, 'ASSIGNMENT', 'STATIC', '{}'::jsonb,
            '2026-11-10T03:00:00Z', '2026-11-10T04:00:00Z', 60, 'OFFLINE', 'WRITTEN', $5)",
    )
    .bind(sem_id)
    .bind(grade_id)
    .bind(subject_id)
    .bind(pkg)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let app = make_app(make_state(pool, &server.uri())?);
    let (status, resp) = send_json(
        &app,
        Method::GET,
        "/exam-activities/readiness?date=2026-11-10",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(resp["data"].as_array().map(Vec::len), Some(2));

    let reqs = server
        .received_requests()
        .await
        .ok_or("missing wiremock requests")?;
    let student_calls = reqs
        .iter()
        .filter(|r| {
            r.url.path().starts_with("/student-enrollments/")
                || r.url.path().starts_with("/students/")
        })
        .count();
    assert_eq!(student_calls, 0);
    Ok(())
}

#[test]
fn openapi_registers_all_thirteen_activity_and_preset_operations() {
    let doc = ExamActivitiesApi::openapi();
    for route in [
        "/exam-activities",
        "/exam-activities/readiness",
        "/exam-activities/{id}",
        "/exam-activities/{id}/auto-status",
        "/exam-activities/{id}/classrooms",
        "/exam-activities/{id}/package",
        "/exam-activities/{id}/participant-numbers/issue",
        "/exam-activities/{id}/policy",
        "/exam-activities/{id}/token/rotate",
        "/exam-policy-presets",
        "/exam-policy-presets/{type}",
    ] {
        assert!(doc.paths.paths.contains_key(route), "missing {route}");
    }
    let op_count: usize = doc
        .paths
        .paths
        .values()
        .map(|item| {
            [
                item.get.is_some(),
                item.post.is_some(),
                item.patch.is_some(),
                item.put.is_some(),
                item.delete.is_some(),
            ]
            .into_iter()
            .filter(|present| *present)
            .count()
        })
        .sum();
    assert_eq!(op_count, 13);
}
