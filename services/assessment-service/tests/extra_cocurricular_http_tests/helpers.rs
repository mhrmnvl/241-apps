#![allow(dead_code, reason = "shared helpers for extra/cocurricular tests")]

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use assessment_service::app::build_router;
use assessment_service::platform::academic_lookup::{
    ActiveSemester, ClassroomSummary, ExtracurricularRoster, SemesterSummary, SemesterTypeCode,
    SupervisedClassroom,
};
use assessment_service::platform::enrollment_lookup::EnrollmentSummary;
use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::RwLock;
use uuid::Uuid;
use wiremock::matchers::header;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::common::{
    MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state, send_json,
};

#[derive(Default, Clone)]
pub struct ExtraCocurrWorld {
    pub active_semester: Option<ActiveSemester>,
    pub semesters: HashMap<Uuid, SemesterSummary>,
    pub semester_academic_year: HashMap<Uuid, Uuid>,
    pub academic_year_classrooms: HashMap<Uuid, Vec<SupervisedClassroom>>,
    pub classrooms: HashMap<Uuid, ClassroomSummary>,
    pub supervised_by_employee: HashMap<(Uuid, Uuid), Vec<SupervisedClassroom>>,
    pub rosters_by_semester: HashMap<Uuid, Vec<ExtracurricularRoster>>,
    pub enrollments: HashMap<Uuid, EnrollmentSummary>,
    pub employee_by_user: HashMap<Uuid, Uuid>,
    pub existing_employees: HashSet<Uuid>,
}

struct WorldResponder {
    world: Arc<RwLock<ExtraCocurrWorld>>,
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
        route_semesters_and_rosters(&world, verb, path, &query)
            .or_else(|| route_classrooms(&world, verb, path, &query, &body))
            .or_else(|| route_employee(&world, verb, path))
            .or_else(|| route_enrollments(&world, verb, path, &query, &body))
            .unwrap_or_else(|| ResponseTemplate::new(404))
    }
}

fn ok_json(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": data }))
}

fn parse_q(query: &HashMap<String, String>, key: &str) -> Option<Uuid> {
    query.get(key).and_then(|raw| raw.parse::<Uuid>().ok())
}

fn extract_ids(body: &Value, key: &str) -> Vec<Uuid> {
    body.get(key)
        .and_then(Value::as_array)
        .map_or_default(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .filter_map(|raw| raw.parse::<Uuid>().ok())
                .collect()
        })
}

fn route_semesters_and_rosters(
    world: &ExtraCocurrWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path == "/semesters/active" {
        return Some(ok_json(&json!(world.active_semester)));
    }
    if verb == "GET" && path.starts_with("/semesters/") && path.ends_with("/summary") {
        let id = path
            .trim_start_matches("/semesters/")
            .trim_end_matches("/summary")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(&json!(world.semesters.get(&id))));
    }
    if verb == "GET" && path.starts_with("/semesters/") && path.ends_with("/context") {
        let id = path
            .trim_start_matches("/semesters/")
            .trim_end_matches("/context")
            .parse::<Uuid>()
            .ok()?;
        let ctx = world
            .semester_academic_year
            .get(&id)
            .map(|ay| json!({ "academicYearId": ay }));
        return Some(ok_json(&ctx.unwrap_or(Value::Null)));
    }
    if verb == "GET" && path == "/extracurriculars/rosters" {
        let sem = parse_q(query, "semesterId")?;
        let list = world
            .rosters_by_semester
            .get(&sem)
            .cloned()
            .unwrap_or_default();
        return Some(ok_json(&json!(list)));
    }
    None
}

fn route_classrooms(
    world: &ExtraCocurrWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path == "/classrooms/supervised" {
        let emp = parse_q(query, "employeeId")?;
        let sem = parse_q(query, "semesterId")?;
        let list = world
            .supervised_by_employee
            .get(&(emp, sem))
            .cloned()
            .unwrap_or_default();
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path == "/classrooms/supervises" {
        let emp = parse_q(query, "employeeId")?;
        let cls = parse_q(query, "classroomId")?;
        let sem = parse_q(query, "semesterId")?;
        let supervises = world
            .supervised_by_employee
            .get(&(emp, sem))
            .is_some_and(|rooms| rooms.iter().any(|r| r.id == cls));
        return Some(ok_json(&json!({ "supervises": supervises })));
    }
    if verb == "GET" && path.starts_with("/classrooms/by-academic-year/") {
        let ay = path
            .trim_start_matches("/classrooms/by-academic-year/")
            .parse::<Uuid>()
            .ok()?;
        let list = world
            .academic_year_classrooms
            .get(&ay)
            .cloned()
            .unwrap_or_default();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/classrooms/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.classrooms.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    None
}

fn route_employee(world: &ExtraCocurrWorld, verb: &str, path: &str) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/employees/by-user/") {
        let uid = path
            .trim_start_matches("/employees/by-user/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(
            &json!({ "employeeId": world.employee_by_user.get(&uid) }),
        ));
    }
    if verb == "GET" && path.starts_with("/employees/") && path.ends_with("/exists") {
        let id = path
            .trim_start_matches("/employees/")
            .trim_end_matches("/exists")
            .parse::<Uuid>()
            .ok()?;
        let exists = world.existing_employees.contains(&id);
        return Some(ok_json(&json!({ "exists": exists })));
    }
    None
}

fn route_enrollments(
    world: &ExtraCocurrWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "POST" && path == "/student-enrollments/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.enrollments.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/student-enrollments/search" {
        let sem = body
            .get("semesterId")
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<Uuid>().ok());
        let list: Vec<_> = world
            .enrollments
            .values()
            .filter(|e| sem.is_none_or(|s| e.semester_id == s))
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path.starts_with("/student-enrollments/by-classroom/") {
        let cls = path
            .trim_start_matches("/student-enrollments/by-classroom/")
            .parse::<Uuid>()
            .ok()?;
        let sem = parse_q(query, "semesterId");
        let list: Vec<_> = world
            .enrollments
            .values()
            .filter(|e| e.classroom_id == cls && sem.is_none_or(|s| e.semester_id == s))
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    None
}

pub struct TestCtx {
    pub app: Router,
    pub _server: MockServer,
}

pub async fn setup_app(
    pool: PgPool,
    world: ExtraCocurrWorld,
    identity: MockIdentityPort,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    let shared = Arc::new(RwLock::new(world));
    Mock::given(header("x-provisioning-token", PROVISIONING_TOKEN))
        .respond_with(WorldResponder { world: shared })
        .mount(&server)
        .await;
    let state = build_single_server_state(pool, &server.uri(), Arc::new(identity))?;
    Ok(TestCtx {
        app: build_router(state),
        _server: server,
    })
}

pub fn register_semester(
    world: &mut ExtraCocurrWorld,
    sem_id: Uuid,
    ay_id: Uuid,
    type_name: &str,
    active: bool,
) {
    let type_code = if type_name == "Genap" {
        SemesterTypeCode::Even
    } else {
        SemesterTypeCode::Odd
    };
    world.semesters.insert(
        sem_id,
        SemesterSummary {
            id: sem_id,
            type_code,
            type_name: Some(type_name.to_owned()),
            academic_year_name: Some("2026/2027".to_owned()),
        },
    );
    world.semester_academic_year.insert(sem_id, ay_id);
    if active {
        world.active_semester = Some(ActiveSemester {
            id: sem_id,
            academic_year_id: ay_id,
            type_code,
            type_name: Some(type_name.to_owned()),
            academic_year_name: Some("2026/2027".to_owned()),
        });
    }
}

pub fn make_classroom(
    id: Uuid,
    code: &str,
    grade_id: Uuid,
    grade_name: &str,
    grade_level: i32,
) -> (ClassroomSummary, SupervisedClassroom) {
    let summary = ClassroomSummary {
        id,
        code: Some(code.to_owned()),
        name: Some(code.to_owned()),
        grade_id: Some(grade_id),
        grade_level: Some(grade_level),
        grade_name: Some(grade_name.to_owned()),
    };
    let supervised = SupervisedClassroom {
        id,
        code: code.to_owned(),
        name: Some(code.to_owned()),
        grade_id: Some(grade_id),
        grade_name: Some(grade_name.to_owned()),
        grade_level: Some(grade_level),
    };
    (summary, supervised)
}

pub fn make_enrollment(
    id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    name: &str,
    nis: &str,
    nisn: &str,
    gender: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id,
        student_id: Uuid::new_v4(),
        classroom_id,
        semester_id,
        status: Some("ACTIVE".to_owned()),
        student_user_id: Some(Uuid::new_v4()),
        student_nis: Some(nis.to_owned()),
        student_nisn: Some(nisn.to_owned()),
        student_gender: Some(gender.to_owned()),
        student_name: Some(name.to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

pub async fn get(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::GET, uri, token, None, None).await
}

pub async fn post(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::POST, uri, token, None, Some(body)).await
}

pub async fn put(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::PUT, uri, token, None, Some(body)).await
}

pub async fn patch(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::PATCH, uri, token, None, Some(body)).await
}

pub async fn del(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::DELETE, uri, token, None, None).await
}

pub fn assert_err_result(res: TestResult) -> TestResult {
    res
}
