use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use assessment_service::app::build_router;
use assessment_service::platform::academic_lookup::{ScheduleRef, TeachingAssignmentDetail};
use assessment_service::platform::enrollment_lookup::EnrollmentSummary;
use assessment_service::platform::presence_lookup::{GateSuggestion, HttpPresenceLookup};
use axum::Router;
use axum::http::{Method, StatusCode};
use jiff::civil::Date;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::RwLock;
use uuid::Uuid;
use wiremock::matchers::{header, method};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::common::{
    MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state,
    make_service_client, send_json,
};

pub const PRESENCE_FAIL_500: u8 = 1;
pub const PRESENCE_TIMEOUT: u8 = 2;

#[derive(Default, Clone)]
pub struct AttendanceWorld {
    pub schedules: HashMap<Uuid, ScheduleRef>,
    pub assignments: HashMap<Uuid, TeachingAssignmentDetail>,
    pub enrollments: HashMap<Uuid, EnrollmentSummary>,
    pub student_by_user: HashMap<Uuid, Uuid>,
    pub gate_rows: Vec<GateSuggestion>,
    pub presence_mode: Arc<AtomicU8>,
}

struct WorldResponder {
    world: Arc<RwLock<AttendanceWorld>>,
}

impl Respond for WorldResponder {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        let world = match self.world.try_read() {
            Ok(guard) => guard.clone(),
            Err(_) => return ResponseTemplate::new(503),
        };
        let path = req.url.path();
        let query: HashMap<String, String> = req
            .url
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let verb = req.method.as_str();
        route_academic(&world, verb, path, &body)
            .or_else(|| route_enrollments(&world, verb, path, &query, &body))
            .or_else(|| route_students_presence(&world, verb, path))
            .unwrap_or_else(|| ResponseTemplate::new(404))
    }
}

fn route_academic(
    world: &AttendanceWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "POST" && path == "/schedules/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.schedules.get(id).copied())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/teaching-assignments/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.assignments.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    None
}

fn route_enrollments(
    world: &AttendanceWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/student-enrollments/summary/") {
        let id = path
            .trim_start_matches("/student-enrollments/summary/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(&json!(world.enrollments.get(&id))));
    }
    if verb == "POST" && path == "/student-enrollments/search" {
        return Some(ok_json(&json!(filter_enrollments(world, body))));
    }
    if verb == "GET" && path.starts_with("/student-enrollments/by-classroom/") {
        let cls = path
            .trim_start_matches("/student-enrollments/by-classroom/")
            .parse::<Uuid>()
            .ok()?;
        let sem = query.get("semesterId").and_then(|s| s.parse::<Uuid>().ok());
        let list: Vec<_> = world
            .enrollments
            .values()
            .filter(|e| e.classroom_id == cls && sem.is_none_or(|s| e.semester_id == s))
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/student-enrollments/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.enrollments.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/student-enrollments/count-active" {
        let ids = extract_ids(body, "ids");
        let count = ids
            .iter()
            .filter(|id| {
                world.enrollments.get(id).and_then(|e| e.status.as_deref()) == Some("ACTIVE")
            })
            .count();
        return Some(ok_json(&json!({ "count": count })));
    }
    None
}

fn filter_enrollments(world: &AttendanceWorld, body: &Value) -> Vec<EnrollmentSummary> {
    let student = body
        .get("studentId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    let classroom = body
        .get("classroomId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    let semester = body
        .get("semesterId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    world
        .enrollments
        .values()
        .filter(|e| {
            student.is_none_or(|id| e.student_id == id)
                && classroom.is_none_or(|id| e.classroom_id == id)
                && semester.is_none_or(|id| e.semester_id == id)
        })
        .cloned()
        .collect()
}

fn route_students_presence(
    world: &AttendanceWorld,
    verb: &str,
    path: &str,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/students/by-user/") {
        let uid = path
            .trim_start_matches("/students/by-user/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(
            &json!({ "studentId": world.student_by_user.get(&uid) }),
        ));
    }
    if verb == "POST" && path == "/daily-presences/by-users" {
        let mode = world.presence_mode.load(Ordering::SeqCst);
        if mode == PRESENCE_FAIL_500 {
            return Some(ResponseTemplate::new(500));
        }
        if mode == PRESENCE_TIMEOUT {
            return Some(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(350))
                    .set_body_json(json!({ "data": [] })),
            );
        }
        return Some(ok_json(&json!(world.gate_rows)));
    }
    None
}

fn extract_ids(body: &Value, field: &str) -> Vec<Uuid> {
    body.get(field)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .filter_map(|s| s.parse::<Uuid>().ok())
                .collect()
        })
        .unwrap_or_default()
}

fn ok_json(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": data }))
}

pub struct TestCtx {
    pub app: Router,
    pub pool: PgPool,
    pub presence_mode: Arc<AtomicU8>,
    _server: MockServer,
}

pub async fn setup_app(
    pool: PgPool,
    world: AttendanceWorld,
    identity: MockIdentityPort,
    presence_timeout: Option<Duration>,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let presence_mode = Arc::clone(&world.presence_mode);
    let server = MockServer::start().await;
    let shared = Arc::new(RwLock::new(world));
    for verb in ["GET", "POST"] {
        Mock::given(header("x-provisioning-token", PROVISIONING_TOKEN))
            .and(method(verb))
            .respond_with(WorldResponder {
                world: Arc::clone(&shared),
            })
            .mount(&server)
            .await;
    }
    let mut state = build_single_server_state(pool.clone(), &server.uri(), Arc::new(identity))?;
    if let Some(timeout) = presence_timeout {
        let client = make_service_client(timeout)?;
        state.presence = Arc::new(HttpPresenceLookup::new(client, server.uri()));
    }
    Ok(TestCtx {
        app: build_router(state),
        pool,
        presence_mode,
        _server: server,
    })
}

pub fn make_enrollment(
    id: Uuid,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    user_id: Option<Uuid>,
    name: &str,
    status: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id,
        student_id,
        classroom_id,
        semester_id,
        status: Some(status.to_owned()),
        student_user_id: user_id,
        student_nis: Some("241001".to_owned()),
        student_nisn: Some("0099887766".to_owned()),
        student_gender: Some("MALE".to_owned()),
        student_name: Some(name.to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

pub fn make_assignment(ta_id: Uuid, cls: Uuid, sem: Uuid) -> TeachingAssignmentDetail {
    TeachingAssignmentDetail {
        id: ta_id,
        employee_id: Uuid::new_v4(),
        classroom_id: cls,
        subject_id: Uuid::new_v4(),
        semester_id: sem,
        subject_code: Some("MTK".to_owned()),
        subject_name: "Matematika".to_owned(),
        classroom_code: "7A".to_owned(),
        classroom_name: Some("VII A".to_owned()),
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: Some(75),
        employee_user_id: Some(Uuid::new_v4()),
    }
}

pub async fn insert_attendance_row(
    pool: &PgPool,
    id: Uuid,
    enrollment_id: Uuid,
    schedule_id: Option<Uuid>,
    date: &str,
    status: &str,
    deleted: bool,
) -> TestResult {
    let parsed = date.parse::<Date>()?;
    sqlx::query(
        "INSERT INTO attendances (id, enrollment_id, schedule_id, date, status, deleted_at) \
         VALUES ($1, $2, $3, $4, $5, CASE WHEN $6 THEN NOW() ELSE NULL END)",
    )
    .bind(id)
    .bind(enrollment_id)
    .bind(schedule_id)
    .bind(jiff_sqlx::Date::from(parsed))
    .bind(status)
    .bind(deleted)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get(
    ctx: &TestCtx,
    uri: &str,
    tok: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::GET, uri, tok, None, None).await
}

pub async fn post(
    ctx: &TestCtx,
    uri: &str,
    tok: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::POST, uri, tok, None, Some(body)).await
}

pub async fn patch(
    ctx: &TestCtx,
    uri: &str,
    tok: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::PATCH, uri, tok, None, Some(body)).await
}

pub async fn del(
    ctx: &TestCtx,
    uri: &str,
    tok: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::DELETE, uri, tok, None, None).await
}
