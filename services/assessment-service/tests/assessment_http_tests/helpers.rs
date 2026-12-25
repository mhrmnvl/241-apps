use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use assessment_service::app::build_router;
use assessment_service::clients::academic_lookup::TeachingAssignmentDetail;
use assessment_service::clients::enrollment_lookup::EnrollmentSummary;
use assessment_service::clients::profile_lookup::ProfileSummary;
use assessment_service::state::AssessmentState;
use axum::Router;
use axum::http::Method;
use jiff::Timestamp;
use platform_core::identity::Identity;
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
pub(crate) struct PlatformWorld {
    pub assignments: HashMap<Uuid, TeachingAssignmentDetail>,
    pub enrollments: HashMap<Uuid, EnrollmentSummary>,
    pub profiles: HashMap<Uuid, ProfileSummary>,
    pub employee_by_user: HashMap<Uuid, Uuid>,
    pub student_by_user: HashMap<Uuid, Uuid>,
    pub supervisors: HashSet<(Uuid, Uuid, Uuid)>,
}

struct WorldResponder {
    world: Arc<RwLock<PlatformWorld>>,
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
        route_mock(&world, req.method.as_str(), path, &query, &body)
    }
}

fn route_mock(
    world: &PlatformWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> ResponseTemplate {
    if let Some(resp) = route_academic(world, verb, path, query, body) {
        return resp;
    }
    if let Some(resp) = route_student_employee_profile(world, verb, path, query, body) {
        return resp;
    }
    ResponseTemplate::new(404)
}

fn route_academic(
    world: &PlatformWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path == "/teaching-assignments/find" {
        let cls = parse_q(query, "classroomId")?;
        let sub = parse_q(query, "subjectId")?;
        let sem = parse_q(query, "semesterId")?;
        let found = world
            .assignments
            .values()
            .find(|a| a.classroom_id == cls && a.subject_id == sub && a.semester_id == sem)
            .map(|a| json!({ "id": a.id }));
        return Some(ok_json(&found.unwrap_or(Value::Null)));
    }
    if verb == "GET" && path.starts_with("/teaching-assignments/") && path.ends_with("/exists") {
        let id = path
            .trim_start_matches("/teaching-assignments/")
            .trim_end_matches("/exists")
            .parse::<Uuid>()
            .ok()?;
        let exists = match (world.assignments.get(&id), parse_q(query, "employeeId")) {
            (Some(a), Some(emp)) => a.employee_id == emp,
            (Some(_), None) => true,
            (None, _) => false,
        };
        return Some(ok_json(&json!({ "exists": exists })));
    }
    if verb == "POST" && path == "/teaching-assignments/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.assignments.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path == "/teaching-assignments/by-classroom" {
        let scope = (
            parse_q(query, "classroomId")?,
            parse_q(query, "semesterId")?,
        );
        let mut list: Vec<_> = world.assignments.values().collect();
        list.retain(|a| (a.classroom_id, a.semester_id) == scope);
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path == "/classrooms/supervises" {
        let emp = parse_q(query, "employeeId")?;
        let cls = parse_q(query, "classroomId")?;
        let sem = parse_q(query, "semesterId")?;
        let ok = world.supervisors.contains(&(emp, cls, sem));
        return Some(ok_json(&json!({ "supervises": ok })));
    }
    None
}

fn route_student_employee_profile(
    world: &PlatformWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if let Some(resp) = route_enrollment(world, verb, path, query, body) {
        return Some(resp);
    }
    if verb == "GET" && path.starts_with("/employees/by-user/") {
        let uid = path
            .trim_start_matches("/employees/by-user/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(
            &json!({ "employeeId": world.employee_by_user.get(&uid) }),
        ));
    }
    if verb == "GET" && path.starts_with("/students/by-user/") {
        let uid = path
            .trim_start_matches("/students/by-user/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(
            &json!({ "studentId": world.student_by_user.get(&uid) }),
        ));
    }
    if verb == "POST" && path == "/profiles/by-ids" {
        let ids = extract_ids(body, "userIds");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.profiles.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    None
}

fn route_enrollment(
    world: &PlatformWorld,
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
    if verb == "POST" && path == "/student-enrollments/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.enrollments.get(id))
            .filter(|e| e.status.as_deref().unwrap_or("ACTIVE") == "ACTIVE")
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/student-enrollments/search" {
        return Some(ok_json(&json!(filter_enrollments(world, body))));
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
    if verb == "POST" && path == "/student-enrollments/count-by-classrooms" {
        return count_by_classrooms_resp(world, body);
    }
    None
}

fn count_by_classrooms_resp(world: &PlatformWorld, body: &Value) -> Option<ResponseTemplate> {
    let sem = body
        .get("semesterId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok())?;
    let counts: Vec<_> = extract_ids(body, "classroomIds")
        .into_iter()
        .map(|cid| {
            let count = world
                .enrollments
                .values()
                .filter(|e| {
                    e.classroom_id == cid
                        && e.semester_id == sem
                        && e.status.as_deref().unwrap_or("ACTIVE") == "ACTIVE"
                })
                .count();
            json!({ "classroomId": cid, "count": count })
        })
        .collect();
    Some(ok_json(&json!(counts)))
}

fn filter_enrollments(world: &PlatformWorld, body: &Value) -> Vec<EnrollmentSummary> {
    let cls = body
        .get("classroomId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    let sem = body
        .get("semesterId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    let stu = body
        .get("studentId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    world
        .enrollments
        .values()
        .filter(|e| {
            cls.is_none_or(|c| e.classroom_id == c)
                && sem.is_none_or(|s| e.semester_id == s)
                && stu.is_none_or(|st| e.student_id == st)
        })
        .cloned()
        .collect()
}

fn parse_q(query: &HashMap<String, String>, key: &str) -> Option<Uuid> {
    query.get(key).and_then(|s| s.parse::<Uuid>().ok())
}

fn extract_ids(body: &Value, field: &str) -> Vec<Uuid> {
    body.get(field)
        .and_then(Value::as_array)
        .map_or_default(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .filter_map(|s| s.parse::<Uuid>().ok())
                .collect()
        })
}

fn ok_json(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "data": data }))
}

pub(crate) struct TestCtx {
    pub app: Router,
    pub pool: PgPool,
    pub server: MockServer,
}

pub(crate) async fn setup_app(
    pool: PgPool,
    world: PlatformWorld,
    identity: MockIdentityPort,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    Mock::given(header("x-provisioning-token", PROVISIONING_TOKEN))
        .respond_with(WorldResponder {
            world: Arc::new(RwLock::new(world)),
        })
        .mount(&server)
        .await;
    let state: AssessmentState =
        build_single_server_state(pool.clone(), &server.uri(), Arc::new(identity))?;
    Ok(TestCtx {
        app: build_router(state),
        pool,
        server,
    })
}

pub(crate) fn make_assignment(
    id: Uuid,
    employee_id: Uuid,
    employee_user_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> TeachingAssignmentDetail {
    TeachingAssignmentDetail {
        id,
        employee_id,
        classroom_id,
        subject_id,
        semester_id,
        subject_code: Some("MTK".to_owned()),
        subject_name: "Matematika".to_owned(),
        classroom_code: "7A".to_owned(),
        classroom_name: Some("VII A".to_owned()),
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: Some(75),
        employee_user_id: Some(employee_user_id),
    }
}

pub(crate) fn make_enrollment(
    id: Uuid,
    student_id: Uuid,
    student_user_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    name: &str,
    status: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id,
        student_id,
        classroom_id,
        semester_id,
        status: Some(status.to_owned()),
        student_user_id: Some(student_user_id),
        student_nis: Some("241001".to_owned()),
        student_nisn: Some("0099887766".to_owned()),
        student_gender: Some("MALE".to_owned()),
        student_name: Some(name.to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

pub(crate) fn make_profile(user_id: Uuid, name: &str) -> ProfileSummary {
    ProfileSummary {
        user_id,
        username: format!("nip-{user_id}"),
        is_active: true,
        name: name.to_owned(),
        gender: "MALE".to_owned(),
        nik: "320401".to_owned(),
        avatar_storage_key: None,
        birth_place: "Garut".to_owned(),
        birth_date: "1990-01-01".to_owned(),
        email: None,
        phone: None,
        religion_name: Some("Islam".to_owned()),
    }
}

pub(crate) fn full_identity(
    identity: MockIdentityPort,
    token: &str,
    user_id: Uuid,
    perms: &[&str],
) -> MockIdentityPort {
    identity.with_identity(
        token,
        Identity {
            user_id: user_id.to_string(),
            username: format!("u-{user_id}"),
            session_id: format!("s-{user_id}"),
            roles: Vec::new(),
            permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
        },
    )
}

pub(crate) struct ExamScoreSeed<'a> {
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    pub student_name: &'a str,
    pub exam_title: &'a str,
    pub exam_type: Option<&'a str>,
    pub score: f64,
}

pub(crate) async fn insert_exam_score(
    pool: &PgPool,
    ta: &TeachingAssignmentDetail,
    seed: ExamScoreSeed<'_>,
) -> TestResult {
    let graded_at: Timestamp = Timestamp::now();
    sqlx::query(
        "INSERT INTO exam_scores (exam_session_id, enrollment_id, student_id, student_name, subject_id, grade_id, classroom_id, semester_id, exam_title, exam_type, raw_score, max_score, score, graded_at) \
         VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 100, $10, $11)",
    )
    .bind(seed.enrollment_id)
    .bind(seed.student_id)
    .bind(seed.student_name)
    .bind(ta.subject_id)
    .bind(ta.classroom_grade_id)
    .bind(ta.classroom_id)
    .bind(ta.semester_id)
    .bind(seed.exam_title)
    .bind(seed.exam_type)
    .bind(seed.score)
    .bind(jiff_sqlx::Timestamp::from(graded_at))
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn post(
    ctx: &TestCtx,
    uri: &str,
    token: &str,
    body: Value,
) -> Result<(axum::http::StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::POST, uri, Some(token), None, Some(body)).await
}

pub(crate) async fn patch(
    ctx: &TestCtx,
    uri: &str,
    token: &str,
    body: Value,
) -> Result<(axum::http::StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::PATCH, uri, Some(token), None, Some(body)).await
}

pub(crate) async fn put(
    ctx: &TestCtx,
    uri: &str,
    token: &str,
    body: Value,
) -> Result<(axum::http::StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::PUT, uri, Some(token), None, Some(body)).await
}

pub(crate) async fn get(
    ctx: &TestCtx,
    uri: &str,
    token: &str,
) -> Result<(axum::http::StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::GET, uri, Some(token), None, None).await
}

pub(crate) async fn del(
    ctx: &TestCtx,
    uri: &str,
    token: &str,
) -> Result<(axum::http::StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(&ctx.app, Method::DELETE, uri, Some(token), None, None).await
}
