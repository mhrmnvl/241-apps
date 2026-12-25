mod common;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use exam_service::clients::academic::{HttpAcademicLookup, TeachingAssignmentRef};
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_activities::ExamDeliveryMode;
use exam_service::modules::exam_schedules::{
    ExamScheduleGradingQuery, ExamScheduleKind, ExamScheduleStatus, ExamSchedulesApi, MakeupReason,
    find_makeups_for_student, find_makeups_of, find_participation, find_schedule_by_id,
    find_schedules_by_ids, find_schedules_for_classroom, find_schedules_for_grading,
    list_offline_by_semester, list_schedule_ids_by_package, list_schedule_participants,
    list_schedules_for_event_window, router,
};
use exam_service::shared::access_code::{STATIC_SLOT_ORIGIN, derive_access_code};
use exam_service::shared::policy::ExamCategory;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Semaphore;
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SECRET: &str = "secret-at-least-thirty-two-chars!!";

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

fn make_state(pool: PgPool, mock_uri: &str) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    Ok(ExamState {
        pool,
        tz: jakarta_tz(),
        access_code_secret: SECRET.to_owned(),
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
    router().with_state(state)
}

async fn req_json(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method_val).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let request = match body {
        Some(v) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&v)?))?,
        None => builder.body(Body::empty())?,
    };
    let resp = app.clone().oneshot(request).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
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

async fn mount_semester(server: &MockServer, semester_id: Uuid, year_id: Uuid) {
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": semester_id, "academicYearId": year_id, "typeCode": "ODD" }
        })))
        .mount(server)
        .await;
}

async fn mount_classrooms(server: &MockServer, classrooms: Value) {
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": classrooms })))
        .mount(server)
        .await;
}

async fn mount_teacher_assignments(
    server: &MockServer,
    user_id: Uuid,
    emp_id: Uuid,
    semester_id: Uuid,
    pairs: Value,
) {
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{user_id}")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "employeeId": emp_id } })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", emp_id.to_string()))
        .and(query_param("semesterId", semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": pairs })))
        .mount(server)
        .await;
}

async fn mount_roster_and_profiles(
    server: &MockServer,
    classroom_id: Uuid,
    semester_id: Uuid,
    students: &[(Uuid, Uuid, &str, &str)],
) {
    let enrollments: Vec<Value> = students
        .iter()
        .map(|(sid, _, _, _)| {
            json!({
                "id": Uuid::new_v4(),
                "studentId": sid,
                "classroomId": classroom_id,
                "semesterId": semester_id
            })
        })
        .collect();
    let student_rows: Vec<Value> = students
        .iter()
        .map(|(sid, uid, nis, _)| json!({ "id": sid, "userId": uid, "nis": nis }))
        .collect();
    let profiles: Vec<Value> = students
        .iter()
        .map(|(_, uid, _, name)| json!({ "userId": uid, "name": name }))
        .collect();

    Mock::given(method("GET"))
        .and(path(format!(
            "/student-enrollments/by-classroom/{classroom_id}"
        )))
        .and(query_param("semesterId", semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": enrollments })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": student_rows })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": profiles })))
        .mount(server)
        .await;
}

async fn seed_package(
    pool: &PgPool,
    subject_id: Uuid,
    grade_id: Uuid,
    status: &str,
    title: &str,
    created_by_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(title)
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

async fn seed_session(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
    status: &str,
    submitted_at: Option<Timestamp>,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = Timestamp::now();
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at, status, submitted_at)
         VALUES ($1, $2, $3, $4, 'seed-123', $5, $6, $6, $7, $8)",
    )
    .bind(id)
    .bind(schedule_id)
    .bind(student_id)
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(1)))
    .bind(status)
    .bind((submitted_at).map(jiff_sqlx::Timestamp::from))
    .execute(pool)
    .await?;
    Ok(id)
}

fn future_window() -> (Timestamp, Timestamp) {
    let raw = Timestamp::now() + SignedDuration::from_hours(2);
    let start = Timestamp::from_second(raw.as_second()).unwrap_or(raw);
    let end = start + SignedDuration::from_hours(3);
    (start, end)
}

#[test]
fn openapi_registers_all_12_schedule_and_makeup_operations() -> TestResult {
    let doc = ExamSchedulesApi::openapi();
    let json_val = serde_json::to_value(&doc)?;
    let paths = json_val["paths"].as_object().ok_or("missing paths")?;
    let mut ops = Vec::new();
    for (p, item) in paths {
        if let Some(obj) = item.as_object() {
            for m in ["get", "post", "put", "patch", "delete"] {
                if obj.contains_key(m) {
                    ops.push(format!("{} {p}", m.to_uppercase()));
                }
            }
        }
    }
    ops.sort();
    let expected = vec![
        "DELETE /exam-schedules/{id}/participants/{studentId}",
        "GET /exam-schedules",
        "GET /exam-schedules/{id}",
        "GET /exam-schedules/{id}/absentees",
        "GET /exam-schedules/{id}/access-code",
        "GET /exam-schedules/{id}/participants",
        "PATCH /exam-schedules/{id}",
        "POST /exam-schedules",
        "POST /exam-schedules/{id}/access-code/rotate",
        "POST /exam-schedules/{id}/cancel",
        "POST /exam-schedules/{id}/makeups",
        "POST /exam-schedules/{id}/participants",
    ];
    assert_eq!(ops, expected);

    let sched_props = json_val["components"]["schemas"]["ExamScheduleDto"]["properties"]
        .as_object()
        .ok_or("missing ExamScheduleDto schema")?;
    for key in sched_props.keys() {
        let lower = key.to_lowercase();
        assert!(!lower.contains("token"), "leaked field {key}");
        assert!(!lower.contains("access"), "leaked field {key}");
        assert!(!lower.contains("code"), "leaked field {key}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_list_get_schedules_with_package_lock_and_scoping(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let principal_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let room_b = Uuid::new_v4();

    mount_identity(
        &server,
        "admin",
        admin_id,
        &[
            "exam-schedules.read",
            "exam-schedules.create",
            "exam-schedules.manage-all",
            "exam-events.manage",
        ],
    )
    .await;
    mount_identity(
        &server,
        "teacher",
        teacher_id,
        &["exam-schedules.read", "exam-schedules.create"],
    )
    .await;
    mount_identity(
        &server,
        "principal",
        principal_id,
        &["exam-schedules.read", "exam-events.read"],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([
            { "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" },
            { "id": room_b, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII B" }
        ]),
    )
    .await;
    mount_teacher_assignments(
        &server,
        teacher_id,
        emp_id,
        sem_id,
        json!([common::teaching_assignment(subj_id, room_a, grade_id)]),
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "PH 1", teacher_id).await?;
    let (start, end) = future_window();
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (st, created_a) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("teacher"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_a,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "minSubmitMinutes": 20,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let sched_a: Uuid = serde_json::from_value(created_a["data"]["id"].clone())?;
    assert_eq!(created_a["data"]["minSubmitMinutes"], 20);
    assert_eq!(created_a["data"]["category"], "NON_EXAM");
    assert_eq!(created_a["data"]["deliveryMode"], "ONLINE");
    assert_eq!(created_a["data"]["status"], "SCHEDULED");
    assert!(!created_a.to_string().contains("tokenRotation"));

    let pkg_status: String = sqlx::query_scalar("SELECT status FROM exam_packages WHERE id = $1")
        .bind(pkg_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(pkg_status, "LOCKED");

    let (st_unauth, err_unauth) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("teacher"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_b,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::FORBIDDEN);
    assert_eq!(err_unauth["code"], "SCHEDULE_FORBIDDEN");

    let (st_b, created_b) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_b,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st_b, StatusCode::CREATED);
    let sched_b: Uuid = serde_json::from_value(created_b["data"]["id"].clone())?;

    seed_session(&pool, sched_a, Uuid::new_v4(), "IN_PROGRESS", None).await?;

    let (st_list_t, list_t) = req_json(
        &app,
        Method::GET,
        "/exam-schedules?page=1&limit=10",
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_list_t, StatusCode::OK);
    assert_eq!(list_t["meta"]["total"], 1);
    assert_eq!(list_t["data"][0]["id"], sched_a.to_string());
    assert_eq!(list_t["data"][0]["classroomName"], "VII A");
    assert_eq!(list_t["data"][0]["hasSessions"], true);

    let (st_list_p, list_p) = req_json(
        &app,
        Method::GET,
        "/exam-schedules?category=NON_EXAM",
        Some("principal"),
        None,
    )
    .await?;
    assert_eq!(st_list_p, StatusCode::OK);
    assert_eq!(list_p["meta"]["total"], 2);

    let (st_get_b_t, err_get) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{sched_b}"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_get_b_t, StatusCode::FORBIDDEN);
    assert_eq!(err_get["code"], "SCHEDULE_FORBIDDEN");

    let (st_get_b_p, get_b) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{sched_b}"),
        Some("principal"),
        None,
    )
    .await?;
    assert_eq!(st_get_b_p, StatusCode::OK);
    assert_eq!(get_b["data"]["classroomName"], "VII B");
    assert_eq!(get_b["data"]["hasSessions"], false);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_schedule_enforces_event_rules_and_validation(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let committee_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let other_grade = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_ok = Uuid::new_v4();
    let room_wrong_grade = Uuid::new_v4();
    let room_wrong_year = Uuid::new_v4();

    mount_identity(
        &server,
        "admin",
        admin_id,
        &[
            "exam-schedules.create",
            "exam-schedules.manage-all",
            "exam-events.manage",
        ],
    )
    .await;
    mount_identity(
        &server,
        "committee",
        committee_id,
        &["exam-schedules.create", "exam-events.manage"],
    )
    .await;
    mount_identity(&server, "teacher", teacher_id, &["exam-schedules.create"]).await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([
            { "id": room_ok, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" },
            { "id": room_wrong_grade, "gradeId": other_grade, "academicYearId": year_id, "code": "7A", "name": "VIII A" },
            { "id": room_wrong_year, "gradeId": grade_id, "academicYearId": Uuid::new_v4(), "code": "7A", "name": "VII Old" }
        ]),
    )
    .await;
    mount_teacher_assignments(
        &server,
        teacher_id,
        emp_id,
        sem_id,
        json!([common::teaching_assignment(subj_id, room_ok, grade_id)]),
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "UTS", admin_id).await?;
    let draft_pkg = seed_package(&pool, subj_id, grade_id, "DRAFT", "Draft", admin_id).await?;
    let (start, end) = future_window();
    let draft_midterm = seed_event(&pool, sem_id, "MIDTERM", "DRAFT", start, end, admin_id).await?;
    let active_midterm =
        seed_event(&pool, sem_id, "MIDTERM", "ACTIVE", start, end, admin_id).await?;
    let active_final = seed_event(&pool, sem_id, "FINAL", "ACTIVE", start, end, admin_id).await?;
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (st_no_auth, _) =
        req_json(&app, Method::POST, "/exam-schedules", None, Some(json!({}))).await?;
    assert_eq!(st_no_auth, StatusCode::UNAUTHORIZED);

    let (st_ev_daily, body_ev_daily) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_ok,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY",
            "eventId": active_midterm
        })),
    )
    .await?;
    assert_eq!(st_ev_daily, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_ev_daily["code"], "EVENT_NOT_ALLOWED");

    let (st_final_comm, body_final_comm) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("committee"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_ok,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "FINAL",
            "eventId": active_final
        })),
    )
    .await?;
    assert_eq!(st_final_comm, StatusCode::FORBIDDEN);
    assert_eq!(body_final_comm["code"], "FINAL_ADMIN_ONLY");

    let (st_mid_t, body_mid_t) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("teacher"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_ok,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "MIDTERM",
            "eventId": active_midterm
        })),
    )
    .await?;
    assert_eq!(st_mid_t, StatusCode::FORBIDDEN);
    assert_eq!(body_mid_t["code"], "EXAM_ADMIN_ONLY");

    let (st_mid_draft, body_mid_draft) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("committee"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_ok,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "MIDTERM",
            "eventId": draft_midterm
        })),
    )
    .await?;
    assert_eq!(st_mid_draft, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_mid_draft["code"], "MIDTERM_OUTSIDE_EVENT");

    let (st_mid_ok, _) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("committee"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_ok,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "MIDTERM",
            "eventId": active_midterm
        })),
    )
    .await?;
    assert_eq!(st_mid_ok, StatusCode::CREATED);

    let (st_final_ok, created_final) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_ok,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "FINAL",
            "eventId": active_final
        })),
    )
    .await?;
    assert_eq!(st_final_ok, StatusCode::CREATED);
    assert_eq!(created_final["data"]["category"], "EXAM");

    let (st_draft, _) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": draft_pkg,
            "classroomId": room_ok,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st_draft, StatusCode::CONFLICT);

    let (st_grade, _) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_wrong_grade,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st_grade, StatusCode::BAD_REQUEST);

    let (st_year, _) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_wrong_year,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st_year, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_schedule_enforces_post_session_extend_only_and_tristate_event(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();

    mount_identity(
        &server,
        "admin",
        admin_id,
        &[
            "exam-schedules.create",
            "exam-schedules.update",
            "exam-schedules.cancel",
            "exam-schedules.manage-all",
            "exam-events.manage",
        ],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "UTS", admin_id).await?;
    let (start, end) = future_window();
    let later = end + SignedDuration::from_hours(2);
    let ev_id = seed_event(&pool, sem_id, "MIDTERM", "ACTIVE", start, later, admin_id).await?;
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_a,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "MIDTERM",
            "eventId": ev_id
        })),
    )
    .await?;
    let sched_id: Uuid = serde_json::from_value(created["data"]["id"].clone())?;

    let (st_keep, kept) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-schedules/{sched_id}"),
        Some("admin"),
        Some(json!({
            "startsAt": start,
            "endsAt": end + SignedDuration::from_mins(30),
            "durationMinutes": 100,
            "type": "MIDTERM"
        })),
    )
    .await?;
    assert_eq!(st_keep, StatusCode::OK);
    assert_eq!(kept["data"]["eventId"], ev_id.to_string());
    assert_eq!(kept["data"]["durationMinutes"], 100);

    let (st_detach, detached) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-schedules/{sched_id}"),
        Some("admin"),
        Some(json!({
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY",
            "eventId": null
        })),
    )
    .await?;
    assert_eq!(st_detach, StatusCode::OK);
    assert!(detached["data"]["eventId"].is_null());
    assert_eq!(detached["data"]["type"], "DAILY");

    seed_session(&pool, sched_id, Uuid::new_v4(), "IN_PROGRESS", None).await?;

    let (st_ext, extended) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-schedules/{sched_id}"),
        Some("admin"),
        Some(json!({
            "startsAt": start,
            "endsAt": later,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st_ext, StatusCode::OK);
    assert_eq!(extended["data"]["endsAt"], json!(later));

    for bad_body in [
        json!({ "startsAt": start + SignedDuration::from_mins(5), "endsAt": later, "durationMinutes": 90, "type": "DAILY" }),
        json!({ "startsAt": start, "endsAt": end, "durationMinutes": 90, "type": "DAILY" }),
        json!({ "startsAt": start, "endsAt": later, "durationMinutes": 60, "type": "DAILY" }),
        json!({ "startsAt": start, "endsAt": later, "durationMinutes": 90, "type": "ASSIGNMENT" }),
        json!({ "startsAt": start, "endsAt": later, "durationMinutes": 90, "type": "DAILY", "eventId": ev_id }),
    ] {
        let (st_bad, body_bad) = req_json(
            &app,
            Method::PATCH,
            &format!("/exam-schedules/{sched_id}"),
            Some("admin"),
            Some(bad_body),
        )
        .await?;
        assert_eq!(st_bad, StatusCode::CONFLICT);
        assert_eq!(body_bad["code"], "SCHEDULE_HAS_SESSIONS");
    }

    let (st_cancel_sess, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{sched_id}/cancel"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_cancel_sess, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn access_code_rotate_and_cancel_enforces_token_modes_and_errors(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();

    mount_identity(
        &server,
        "admin",
        admin_id,
        &[
            "exam-schedules.create",
            "exam-schedules.cancel",
            "exam-schedules.access-code",
            "exam-schedules.manage-all",
        ],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "PH", admin_id).await?;
    let (start, end) = future_window();
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_a,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    let sched_id: Uuid = serde_json::from_value(created["data"]["id"].clone())?;

    let (st_code, code0) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{sched_id}/access-code"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_code, StatusCode::OK);
    assert_eq!(code0["data"]["rotation"], 0);
    let first_code = code0["data"]["accessCode"].as_str().ok_or("missing code")?;
    assert_eq!(first_code.len(), 6);

    let (st_rot, code1) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{sched_id}/access-code/rotate"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_rot, StatusCode::OK);
    assert_eq!(code1["data"]["rotation"], 1);
    assert_ne!(code1["data"]["accessCode"], code0["data"]["accessCode"]);

    let (st_cancel, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{sched_id}/cancel"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_cancel, StatusCode::NO_CONTENT);

    let (st_c2, body_c2) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{sched_id}/cancel"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_c2, StatusCode::CONFLICT);
    assert_eq!(body_c2["code"], "SCHEDULE_CANCELLED");

    let (st_code_c, body_code_c) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{sched_id}/access-code"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_code_c, StatusCode::CONFLICT);
    assert_eq!(body_code_c["code"], "SCHEDULE_CANCELLED");

    let offline_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, delivery_mode, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, type, created_by_id)
         VALUES ($1, 'OFFLINE', NULL, $2, $3, $4, $5, 60, 'DAILY', $6)",
    )
    .bind(offline_id)
    .bind(room_a)
    .bind(sem_id)
    .bind(jiff_sqlx::Timestamp::from(start))
    .bind(jiff_sqlx::Timestamp::from(end))
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let (st_off, body_off) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{offline_id}/access-code"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_off, StatusCode::CONFLICT);
    assert_eq!(body_off["code"], "OFFLINE_NO_TOKEN");

    let unpackaged_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, delivery_mode, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, type, created_by_id)
         VALUES ($1, 'ONLINE', NULL, $2, $3, $4, $5, 60, 'DAILY', $6)",
    )
    .bind(unpackaged_id)
    .bind(room_a)
    .bind(sem_id)
    .bind(jiff_sqlx::Timestamp::from(start))
    .bind(jiff_sqlx::Timestamp::from(end))
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let (st_np, body_np) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{unpackaged_id}/access-code/rotate"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_np, StatusCode::CONFLICT);
    assert_eq!(body_np["code"], "PACKAGE_MISSING");

    let static_act_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, grade_id, subject_id, package_id, type, token_mode, token_rotation, policy, starts_at, ends_at, duration_minutes, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'DAILY', 'STATIC', 2, '{}'::jsonb, $6, $7, 60, $8)",
    )
    .bind(static_act_id)
    .bind(sem_id)
    .bind(grade_id)
    .bind(subj_id)
    .bind(pkg_id)
    .bind(jiff_sqlx::Timestamp::from(start))
    .bind(jiff_sqlx::Timestamp::from(end))
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let static_sched_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, delivery_mode, package_id, classroom_id, semester_id, activity_id, starts_at, ends_at, duration_minutes, type, created_by_id)
         VALUES ($1, 'ONLINE', $2, $3, $4, $5, $6, $7, 60, 'DAILY', $8)",
    )
    .bind(static_sched_id)
    .bind(pkg_id)
    .bind(room_a)
    .bind(sem_id)
    .bind(static_act_id)
    .bind(jiff_sqlx::Timestamp::from(start))
    .bind(jiff_sqlx::Timestamp::from(end))
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let (st_static, body_static) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{static_sched_id}/access-code"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_static, StatusCode::OK);
    let expected = derive_access_code(
        SECRET,
        &format!("activity:{static_act_id}"),
        2,
        STATIC_SLOT_ORIGIN,
    );
    assert_eq!(body_static["data"]["accessCode"], expected.code);
    assert_eq!(body_static["data"]["rotation"], 2);
    assert_eq!(body_static["data"]["slotIndex"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn absentees_makeups_and_participants_full_lifecycle(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let staff_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();

    let ani = Uuid::new_v4();
    let budi = Uuid::new_v4();
    let citra = Uuid::new_v4();
    let dewi = Uuid::new_v4();

    mount_identity(
        &server,
        "staff",
        staff_id,
        &[
            "exam-schedules.create",
            "exam-schedules.manage-all",
            "exam-grading.manage-all",
        ],
    )
    .await;
    mount_identity(
        &server,
        "teacher",
        teacher_id,
        &["exam-grading.read", "exam-grading.grade"],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
    )
    .await;
    mount_teacher_assignments(
        &server,
        teacher_id,
        emp_id,
        sem_id,
        json!([common::teaching_assignment(subj_id, room_a, grade_id)]),
    )
    .await;
    mount_roster_and_profiles(
        &server,
        room_a,
        sem_id,
        &[
            (dewi, Uuid::new_v4(), "4", "Dewi"),
            (budi, Uuid::new_v4(), "2", "Budi"),
            (ani, Uuid::new_v4(), "1", "Ani"),
            (citra, Uuid::new_v4(), "3", "Citra"),
        ],
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "PH 1", staff_id).await?;
    let alt_pkg = seed_package(
        &pool,
        subj_id,
        grade_id,
        "APPROVED",
        "PH 1 Susulan",
        staff_id,
    )
    .await?;
    let (start, end) = future_window();
    let makeup_start = end + SignedDuration::from_hours(2);
    let makeup_end = makeup_start + SignedDuration::from_hours(3);
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("staff"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_a,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    let orig_id: Uuid = serde_json::from_value(created["data"]["id"].clone())?;

    seed_session(&pool, orig_id, budi, "SUBMITTED", Some(Timestamp::now())).await?;
    seed_session(&pool, orig_id, citra, "IN_PROGRESS", None).await?;
    seed_session(&pool, orig_id, ani, "EXPIRED", None).await?;

    let ev_id = seed_event(
        &pool, sem_id, "MIDTERM", "ACTIVE", start, makeup_end, staff_id,
    )
    .await?;
    let room_row_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_rooms (id, event_id, code, name, capacity) VALUES ($1, $2, 'R1', 'Ruang 1', 30)",
    )
    .bind(room_row_id)
    .bind(ev_id)
    .execute(&pool)
    .await?;
    let rep1 = Uuid::new_v4();
    let rep2 = Uuid::new_v4();
    for rep in [rep1, rep2] {
        sqlx::query(
            "INSERT INTO exam_room_reports (id, room_id, supervisor_slot_id) VALUES ($1, $2, $3)",
        )
        .bind(rep)
        .bind(room_row_id)
        .bind(Uuid::new_v4())
        .execute(&pool)
        .await?;
    }
    sqlx::query(
        "INSERT INTO exam_room_report_absences (id, report_id, student_id, schedule_id, reason, note, recorded_by_id, updated_at)
         VALUES ($1, $2, $3, $4, 'SICK', 'Demam', $5, $6), ($7, $8, $3, $4, 'ABSENT', 'Alpha', $5, $9)",
    )
    .bind(Uuid::new_v4())
    .bind(rep1)
    .bind(ani)
    .bind(orig_id)
    .bind(staff_id)
    .bind(jiff_sqlx::Timestamp::from(Timestamp::now() - SignedDuration::from_mins(10)))
    .bind(Uuid::new_v4())
    .bind(rep2)
    .bind(jiff_sqlx::Timestamp::from(Timestamp::now()))
    .execute(&pool)
    .await?;

    let (st_abs, abs_body) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{orig_id}/absentees"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_abs, StatusCode::OK);
    let rows = abs_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["name"], "Ani");
    assert_eq!(rows[0]["eligible"], true);
    assert_eq!(rows[0]["reportedReason"], "ABSENT");
    assert_eq!(rows[0]["reportedNote"], "Alpha");
    assert_eq!(rows[1]["name"], "Budi");
    assert_eq!(rows[1]["eligible"], false);
    assert_eq!(rows[1]["reason"], "ALREADY_SAT");
    assert_eq!(rows[2]["name"], "Citra");
    assert_eq!(rows[2]["reason"], "IN_PROGRESS");
    assert_eq!(rows[3]["name"], "Dewi");
    assert_eq!(rows[3]["eligible"], true);

    let (st_mk, mk_body) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{orig_id}/makeups"),
        Some("teacher"),
        Some(json!({
            "packageId": alt_pkg,
            "startsAt": makeup_start,
            "endsAt": makeup_end,
            "durationMinutes": 90,
            "participants": [{ "studentId": ani, "reason": "SICK", "note": "Surat dokter" }]
        })),
    )
    .await?;
    assert_eq!(st_mk, StatusCode::CREATED);
    let makeup_id: Uuid = serde_json::from_value(mk_body["data"]["id"].clone())?;
    assert_eq!(mk_body["data"]["kind"], "MAKEUP");
    assert_eq!(mk_body["data"]["makeupOfId"], orig_id.to_string());
    assert_eq!(mk_body["data"]["packageId"], alt_pkg.to_string());

    let (st_add, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{makeup_id}/participants"),
        Some("teacher"),
        Some(json!({
            "participants": [{ "studentId": dewi, "reason": "PERMITTED", "note": null }]
        })),
    )
    .await?;
    assert_eq!(st_add, StatusCode::NO_CONTENT);

    let (st_dupe, body_dupe) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{makeup_id}/participants"),
        Some("teacher"),
        Some(json!({
            "participants": [{ "studentId": ani, "reason": "SICK", "note": null }]
        })),
    )
    .await?;
    assert_eq!(st_dupe, StatusCode::BAD_REQUEST);
    assert_eq!(body_dupe["code"], "NAMED_STUDENT_ALREADY_IN_MAKEUP");
    assert_eq!(body_dupe["data"]["studentName"], "Ani");

    seed_session(&pool, makeup_id, dewi, "IN_PROGRESS", None).await?;

    let (st_parts, parts_body) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{makeup_id}/participants"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_parts, StatusCode::OK);
    let parts = parts_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0]["name"], "Ani");
    assert_eq!(parts[0]["status"], "WAITING");
    assert_eq!(parts[1]["name"], "Dewi");
    assert_eq!(parts[1]["status"], "IN_PROGRESS");

    let (st_del_sess, _) = req_json(
        &app,
        Method::DELETE,
        &format!("/exam-schedules/{makeup_id}/participants/{dewi}"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_del_sess, StatusCode::CONFLICT);

    let (st_del_ok, _) = req_json(
        &app,
        Method::DELETE,
        &format!("/exam-schedules/{makeup_id}/participants/{ani}"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_del_ok, StatusCode::NO_CONTENT);

    let (st_del_last, _) = req_json(
        &app,
        Method::DELETE,
        &format!("/exam-schedules/{makeup_id}/participants/{dewi}"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_del_last, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_makeup_registration_prevented_by_advisory_xact_lock(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let staff_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let ani = Uuid::new_v4();
    let budi = Uuid::new_v4();
    let citra = Uuid::new_v4();

    mount_identity(
        &server,
        "staff",
        staff_id,
        &[
            "exam-schedules.create",
            "exam-schedules.manage-all",
            "exam-grading.manage-all",
        ],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
    )
    .await;
    mount_roster_and_profiles(
        &server,
        room_a,
        sem_id,
        &[
            (ani, Uuid::new_v4(), "1", "Ani"),
            (budi, Uuid::new_v4(), "2", "Budi"),
            (citra, Uuid::new_v4(), "3", "Citra"),
        ],
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "UTS", staff_id).await?;
    let (start, end) = future_window();
    let makeup_start = end + SignedDuration::from_hours(2);
    let makeup_end = makeup_start + SignedDuration::from_hours(3);
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("staff"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_a,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    let orig_id: Uuid = serde_json::from_value(created["data"]["id"].clone())?;

    let payload = json!({
        "startsAt": makeup_start,
        "endsAt": makeup_end,
        "durationMinutes": 90,
        "participants": [{ "studentId": ani, "reason": "SICK", "note": null }]
    });
    let uri = format!("/exam-schedules/{orig_id}/makeups");
    let (r1, r2) = tokio::join!(
        req_json(
            &app,
            Method::POST,
            &uri,
            Some("staff"),
            Some(payload.clone())
        ),
        req_json(&app, Method::POST, &uri, Some("staff"), Some(payload))
    );
    let (s1, _) = r1?;
    let (s2, _) = r2?;
    let created_count = [s1, s2]
        .into_iter()
        .filter(|s| *s == StatusCode::CREATED)
        .count();
    let rejected_count = [s1, s2]
        .into_iter()
        .filter(|s| matches!(*s, StatusCode::CONFLICT | StatusCode::BAD_REQUEST))
        .count();
    assert_eq!(created_count, 1);
    assert_eq!(rejected_count, 1);

    let live_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_schedule_participants p
         JOIN exam_schedules s ON s.id = p.schedule_id
         WHERE p.student_id = $1 AND s.makeup_of_id = $2",
    )
    .bind(ani)
    .bind(orig_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(live_rows, 1);

    let (_, m_a) = req_json(
        &app,
        Method::POST,
        &uri,
        Some("staff"),
        Some(json!({
            "startsAt": makeup_start,
            "endsAt": makeup_end,
            "durationMinutes": 90,
            "participants": [{ "studentId": budi, "reason": "SICK", "note": null }]
        })),
    )
    .await?;
    let makeup_a: Uuid = serde_json::from_value(m_a["data"]["id"].clone())?;
    let makeups = find_makeups_of(&pool, orig_id).await?;
    assert_eq!(makeups.len(), 2);
    let makeup_b = makeups
        .iter()
        .find(|m| m.id != makeup_a)
        .map(|m| m.id)
        .ok_or("missing first makeup")?;

    let add_citra = json!({
        "participants": [{ "studentId": citra, "reason": "ABSENT", "note": null }]
    });
    let uri_a = format!("/exam-schedules/{makeup_a}/participants");
    let uri_b = format!("/exam-schedules/{makeup_b}/participants");
    let (a1, a2) = tokio::join!(
        req_json(
            &app,
            Method::POST,
            &uri_a,
            Some("staff"),
            Some(add_citra.clone())
        ),
        req_json(&app, Method::POST, &uri_b, Some("staff"), Some(add_citra))
    );
    let (sa1, _) = a1?;
    let (sa2, _) = a2?;
    assert_eq!(
        [sa1, sa2]
            .into_iter()
            .filter(|s| *s == StatusCode::NO_CONTENT)
            .count(),
        1
    );
    let citra_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_schedule_participants p
         JOIN exam_schedules s ON s.id = p.schedule_id
         WHERE p.student_id = $1 AND s.makeup_of_id = $2",
    )
    .bind(citra)
    .bind(orig_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(citra_rows, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cross_module_repo_exports_work_against_postgres(pool: PgPool) -> TestResult {
    let user_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let pkg_id = seed_package(&pool, subj_id, grade_id, "LOCKED", "UAS", user_id).await?;
    let now = Timestamp::now();
    let start = now - SignedDuration::from_hours(3);
    let end = now - SignedDuration::from_hours(1);
    let ev_id = seed_event(
        &pool,
        sem_id,
        "FINAL",
        "ACTIVE",
        start,
        now + SignedDuration::from_hours(4),
        user_id,
    )
    .await?;

    let regular_id = Uuid::new_v4();
    let makeup_id = Uuid::new_v4();
    let offline_id = Uuid::new_v4();
    let offline_cancelled_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO exam_schedules
         (id, delivery_mode, package_id, classroom_id, semester_id, event_id, starts_at, ends_at, duration_minutes, type, kind, created_by_id)
         VALUES ($1, 'ONLINE', $2, $3, $4, $5, $6, $7, 90, 'FINAL', 'REGULAR', $8)",
    )
    .bind(regular_id)
    .bind(pkg_id)
    .bind(room_a)
    .bind(sem_id)
    .bind(ev_id)
    .bind(jiff_sqlx::Timestamp::from(start))
    .bind(jiff_sqlx::Timestamp::from(end))
    .bind(user_id)
    .execute(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO exam_schedules
         (id, delivery_mode, package_id, classroom_id, semester_id, event_id, starts_at, ends_at, duration_minutes, type, kind, makeup_of_id, created_by_id)
         VALUES ($1, 'ONLINE', $2, $3, $4, $5, $6, $7, 90, 'FINAL', 'MAKEUP', $8, $9)",
    )
    .bind(makeup_id)
    .bind(pkg_id)
    .bind(room_a)
    .bind(sem_id)
    .bind(ev_id)
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(1)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(3)))
    .bind(regular_id)
    .bind(user_id)
    .execute(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO exam_schedule_participants (id, schedule_id, student_id, reason, note, added_by_id)
         VALUES ($1, $2, $3, 'SICK', 'Demam', $4)",
    )
    .bind(Uuid::new_v4())
    .bind(makeup_id)
    .bind(student_id)
    .bind(user_id)
    .execute(&pool)
    .await?;

    for (id, status) in [
        (offline_id, "SCHEDULED"),
        (offline_cancelled_id, "CANCELLED"),
    ] {
        sqlx::query(
            "INSERT INTO exam_schedules
             (id, delivery_mode, package_id, classroom_id, semester_id, event_id, starts_at, ends_at, duration_minutes, type, kind, status, created_by_id)
             VALUES ($1, 'OFFLINE', NULL, $2, $3, $4, $5, $6, 60, 'FINAL', 'REGULAR', $7, $8)",
        )
        .bind(id)
        .bind(room_a)
        .bind(sem_id)
        .bind(ev_id)
        .bind(jiff_sqlx::Timestamp::from(start))
        .bind(jiff_sqlx::Timestamp::from(end))
        .bind(status)
        .bind(user_id)
        .execute(&pool)
        .await?;
    }

    let fetched = find_schedule_by_id(&pool, regular_id)
        .await?
        .ok_or("missing regular")?;
    assert_eq!(fetched.id, regular_id);
    assert_eq!(fetched.subject_id, Some(subj_id));
    assert_eq!(fetched.package_title.as_deref(), Some("UAS"));
    assert_eq!(fetched.event_name.as_deref(), Some("Periode Ujian"));

    assert_eq!(
        find_schedules_by_ids(&pool, &[regular_id, makeup_id])
            .await?
            .len(),
        2
    );

    let classroom_rows = find_schedules_for_classroom(&pool, room_a, sem_id).await?;
    assert!(classroom_rows.iter().any(|s| s.id == regular_id));
    assert!(
        classroom_rows
            .iter()
            .all(|s| s.kind == ExamScheduleKind::Regular)
    );
    assert!(
        classroom_rows
            .iter()
            .all(|s| s.status == ExamScheduleStatus::Scheduled)
    );

    let makeups = find_makeups_of(&pool, regular_id).await?;
    assert_eq!(makeups.len(), 1);
    assert_eq!(makeups[0].id, makeup_id);

    let student_makeups = find_makeups_for_student(&pool, student_id, sem_id).await?;
    assert_eq!(student_makeups.len(), 1);
    assert_eq!(student_makeups[0].id, makeup_id);

    let part = find_participation(&pool, makeup_id, student_id)
        .await?
        .ok_or("missing participation")?;
    assert_eq!(part.reason, MakeupReason::Sick);
    assert_eq!(list_schedule_participants(&pool, makeup_id).await?.len(), 1);

    let offline = list_offline_by_semester(&pool, sem_id).await?;
    assert_eq!(offline.len(), 1);
    assert_eq!(offline[0].id, offline_id);
    assert_eq!(offline[0].delivery_mode, ExamDeliveryMode::Offline);

    let ev_window = list_schedules_for_event_window(&pool, ev_id, start, end).await?;
    assert!(ev_window.iter().any(|s| s.id == regular_id));
    assert!(ev_window.iter().any(|s| s.id == offline_id));
    assert!(
        ev_window
            .iter()
            .all(|s| s.kind == ExamScheduleKind::Regular)
    );

    let pkg_sched_ids = list_schedule_ids_by_package(&pool, pkg_id).await?;
    assert_eq!(pkg_sched_ids.len(), 2);

    let grading = find_schedules_for_grading(
        &pool,
        &ExamScheduleGradingQuery {
            semester_id: sem_id,
            pairs: Some(vec![TeachingAssignmentRef {
                subject_id: subj_id,
                classroom_id: room_a,
            }]),
            now,
            page: 1,
            limit: 10,
            category: Some(ExamCategory::Exam),
        },
    )
    .await?;
    assert_eq!(grading.total, 2);
    assert!(grading.data.iter().all(|s| s.package_id.is_some()));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn makeup_patch_bounds_committee_final_scope_and_teacher_token_scope(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let committee_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let ani = Uuid::new_v4();
    let budi = Uuid::new_v4();
    let citra = Uuid::new_v4();

    mount_identity(
        &server,
        "admin",
        admin_id,
        &[
            "exam-schedules.create",
            "exam-schedules.update",
            "exam-schedules.manage-all",
            "exam-events.manage",
        ],
    )
    .await;
    mount_identity(
        &server,
        "committee",
        committee_id,
        &["exam-events.manage", "exam-schedules.update"],
    )
    .await;
    mount_identity(
        &server,
        "teacher",
        teacher_id,
        &[
            "exam-grading.read",
            "exam-grading.grade",
            "exam-schedules.access-code",
            "exam-schedules.update",
            "exam-schedules.cancel",
        ],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
    )
    .await;
    mount_teacher_assignments(
        &server,
        teacher_id,
        emp_id,
        sem_id,
        json!([common::teaching_assignment(subj_id, room_a, grade_id)]),
    )
    .await;
    mount_roster_and_profiles(
        &server,
        room_a,
        sem_id,
        &[
            (ani, Uuid::new_v4(), "1", "Ani"),
            (budi, Uuid::new_v4(), "2", "Budi"),
            (citra, Uuid::new_v4(), "3", "Citra"),
        ],
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "UAS", admin_id).await?;
    let (start, end) = future_window();
    let makeup_start = end + SignedDuration::from_hours(2);
    let makeup_end = makeup_start + SignedDuration::from_hours(3);
    let ev_id = seed_event(
        &pool, sem_id, "FINAL", "ACTIVE", start, makeup_end, admin_id,
    )
    .await?;
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("admin"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_a,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "FINAL",
            "eventId": ev_id
        })),
    )
    .await?;
    let orig_id: Uuid = serde_json::from_value(created["data"]["id"].clone())?;

    let (st_t_mk, body_t_mk) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{orig_id}/makeups"),
        Some("teacher"),
        Some(json!({
            "startsAt": makeup_start,
            "endsAt": makeup_end,
            "durationMinutes": 90,
            "participants": [{ "studentId": ani, "reason": "SICK", "note": null }]
        })),
    )
    .await?;
    assert_eq!(st_t_mk, StatusCode::FORBIDDEN);
    assert_eq!(body_t_mk["code"], "EXAM_ADMIN_ONLY");

    let (st_c_mk, body_c_mk) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{orig_id}/makeups"),
        Some("committee"),
        Some(json!({
            "startsAt": makeup_start,
            "endsAt": makeup_end,
            "durationMinutes": 90,
            "participants": [
                { "studentId": ani, "reason": "SICK", "note": null },
                { "studentId": budi, "reason": "ABSENT", "note": null }
            ]
        })),
    )
    .await?;
    assert_eq!(st_c_mk, StatusCode::CREATED);
    let makeup_id: Uuid = serde_json::from_value(body_c_mk["data"]["id"].clone())?;
    assert_eq!(body_c_mk["data"]["eventId"], ev_id.to_string());
    assert_eq!(body_c_mk["data"]["type"], "FINAL");

    let (st_t_code_orig, _) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{orig_id}/access-code"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_t_code_orig, StatusCode::FORBIDDEN);

    let (st_t_code_mk, _) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{makeup_id}/access-code"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_t_code_mk, StatusCode::OK);

    let (st_t_add, body_t_add) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{makeup_id}/participants"),
        Some("teacher"),
        Some(json!({
            "participants": [{ "studentId": citra, "reason": "OTHER", "note": null }]
        })),
    )
    .await?;
    assert_eq!(st_t_add, StatusCode::FORBIDDEN);
    assert_eq!(body_t_add["code"], "EXAM_ADMIN_ONLY");

    let (st_mk_type, _) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-schedules/{makeup_id}"),
        Some("committee"),
        Some(json!({
            "startsAt": makeup_start,
            "endsAt": makeup_end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    assert_eq!(st_mk_type, StatusCode::BAD_REQUEST);

    let (st_mk_early, _) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-schedules/{makeup_id}"),
        Some("committee"),
        Some(json!({
            "startsAt": end - SignedDuration::from_mins(10),
            "endsAt": makeup_end,
            "durationMinutes": 90,
            "type": "FINAL"
        })),
    )
    .await?;
    assert_eq!(st_mk_early, StatusCode::BAD_REQUEST);

    let (st_orig_overlap, _) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-schedules/{orig_id}"),
        Some("admin"),
        Some(json!({
            "startsAt": start,
            "endsAt": makeup_start + SignedDuration::from_mins(30),
            "durationMinutes": 90,
            "type": "FINAL"
        })),
    )
    .await?;
    assert_eq!(st_orig_overlap, StatusCode::CONFLICT);

    seed_session(&pool, orig_id, ani, "SUBMITTED", Some(Timestamp::now())).await?;
    seed_session(&pool, makeup_id, budi, "GRADED", Some(Timestamp::now())).await?;

    let (st_parts, parts_body) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{makeup_id}/participants"),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st_parts, StatusCode::OK);
    let rows = parts_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(rows[0]["name"], "Ani");
    assert_eq!(rows[0]["status"], "SAT_REGULAR");
    assert_eq!(rows[1]["name"], "Budi");
    assert_eq!(rows[1]["status"], "DONE");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_schedules_fails_closed_when_academic_service_unavailable(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();

    mount_identity(
        &server,
        "admin",
        admin_id,
        &["exam-schedules.read", "exam-schedules.manage-all"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "LOCKED", "PH", admin_id).await?;
    let (start, end) = future_window();
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, delivery_mode, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, type, created_by_id)
         VALUES ($1, 'ONLINE', $2, $3, $4, $5, $6, 90, 'DAILY', $7)",
    )
    .bind(Uuid::new_v4())
    .bind(pkg_id)
    .bind(room_a)
    .bind(sem_id)
    .bind(jiff_sqlx::Timestamp::from(start))
    .bind(jiff_sqlx::Timestamp::from(end))
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let app = make_app(make_state(pool, &server.uri())?);
    let (st, _) = req_json(&app, Method::GET, "/exam-schedules", Some("admin"), None).await?;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_remove_participants_enforces_last_participant_and_404_on_double_delete(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let staff_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let ani = Uuid::new_v4();
    let budi = Uuid::new_v4();
    let citra = Uuid::new_v4();

    mount_identity(
        &server,
        "staff",
        staff_id,
        &[
            "exam-schedules.create",
            "exam-schedules.manage-all",
            "exam-grading.manage-all",
        ],
    )
    .await;
    mount_semester(&server, sem_id, year_id).await;
    mount_classrooms(
        &server,
        json!([{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]),
    )
    .await;
    mount_roster_and_profiles(
        &server,
        room_a,
        sem_id,
        &[
            (ani, Uuid::new_v4(), "1", "Ani"),
            (budi, Uuid::new_v4(), "2", "Budi"),
            (citra, Uuid::new_v4(), "3", "Citra"),
        ],
    )
    .await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, "APPROVED", "PH", staff_id).await?;
    let (start, end) = future_window();
    let makeup_start = end + SignedDuration::from_hours(2);
    let makeup_end = makeup_start + SignedDuration::from_hours(3);
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = req_json(
        &app,
        Method::POST,
        "/exam-schedules",
        Some("staff"),
        Some(json!({
            "packageId": pkg_id,
            "classroomId": room_a,
            "startsAt": start,
            "endsAt": end,
            "durationMinutes": 90,
            "type": "DAILY"
        })),
    )
    .await?;
    let orig_id: Uuid = serde_json::from_value(created["data"]["id"].clone())?;

    let (_, mk1) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{orig_id}/makeups"),
        Some("staff"),
        Some(json!({
            "startsAt": makeup_start,
            "endsAt": makeup_end,
            "durationMinutes": 90,
            "participants": [
                { "studentId": ani, "reason": "SICK", "note": null },
                { "studentId": budi, "reason": "ABSENT", "note": null }
            ]
        })),
    )
    .await?;
    let makeup_id: Uuid = serde_json::from_value(mk1["data"]["id"].clone())?;

    let uri_ani = format!("/exam-schedules/{makeup_id}/participants/{ani}");
    let uri_budi = format!("/exam-schedules/{makeup_id}/participants/{budi}");
    let (r1, r2) = tokio::join!(
        req_json(&app, Method::DELETE, &uri_ani, Some("staff"), None),
        req_json(&app, Method::DELETE, &uri_budi, Some("staff"), None)
    );
    let (s1, b1) = r1?;
    let (s2, b2) = r2?;
    match (s1, s2) {
        (StatusCode::NO_CONTENT, StatusCode::CONFLICT) => {
            assert_eq!(b2["code"], "LAST_PARTICIPANT");
        }
        (StatusCode::CONFLICT, StatusCode::NO_CONTENT) => {
            assert_eq!(b1["code"], "LAST_PARTICIPANT");
        }
        other => return Err(format!("expected 204 + 409 LAST_PARTICIPANT, got {other:?}").into()),
    }
    let remaining: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_schedule_participants WHERE schedule_id = $1",
    )
    .bind(makeup_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(remaining, 1);

    let (st_add, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-schedules/{makeup_id}/participants"),
        Some("staff"),
        Some(json!({
            "participants": [{ "studentId": citra, "reason": "OTHER", "note": null }]
        })),
    )
    .await?;
    assert_eq!(st_add, StatusCode::NO_CONTENT);

    let uri_citra = format!("/exam-schedules/{makeup_id}/participants/{citra}");
    let (d1, d2) = tokio::join!(
        req_json(&app, Method::DELETE, &uri_citra, Some("staff"), None),
        req_json(&app, Method::DELETE, &uri_citra, Some("staff"), None)
    );
    let (sd1, _) = d1?;
    let (sd2, _) = d2?;
    assert!(
        matches!(
            (sd1, sd2),
            (StatusCode::NO_CONTENT, StatusCode::NOT_FOUND)
                | (StatusCode::NOT_FOUND, StatusCode::NO_CONTENT)
        ),
        "expected 204 + 404 on concurrent double-delete, got ({sd1}, {sd2})"
    );
    Ok(())
}
