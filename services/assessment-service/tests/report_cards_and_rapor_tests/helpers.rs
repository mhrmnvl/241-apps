#![allow(dead_code, reason = "shared helpers for report cards and rapor tests")]

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use assessment_service::app::build_router;
use assessment_service::clients::academic_lookup::{
    AcademicSettingSummary, ClassroomDetail, ExtracurricularRoster, HomeroomSupervisor,
    ResolvedPassingScore, SemesterContext, StudentAchievement, SubjectPlacementRef, SubjectSummary,
    TeachingAssignmentDetail,
};
use assessment_service::clients::enrollment_lookup::EnrollmentSummary;
use assessment_service::clients::employee_lookup::{EmployeeNumbers, Official};
use assessment_service::clients::profile_lookup::ProfileSummary;
use assessment_service::clients::student_identity::StudentPersonalDataSummary;
use axum::Router;
use axum::http::{Method, StatusCode};
use jiff::civil::Date;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::RwLock;
use uuid::Uuid;
use wiremock::matchers::header;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::common::{
    MockAuditLogClient, MockIdentityPort, PROVISIONING_TOKEN, build_single_server_state, send_json,
};

#[derive(Default, Clone)]
pub(crate) struct ReportWorld {
    pub setting: Option<AcademicSettingSummary>,
    pub active_semester: Option<SemesterContext>,
    pub semesters: HashMap<Uuid, SemesterContext>,
    pub classrooms: HashMap<Uuid, ClassroomDetail>,
    pub supervises: HashMap<(Uuid, Uuid, Uuid), bool>,
    pub homeroom_supervisors: HashMap<(Uuid, Uuid), HomeroomSupervisor>,
    pub teaching_assignments: HashMap<Uuid, TeachingAssignmentDetail>,
    pub passing_scores: Vec<ResolvedPassingScore>,
    pub extracurricular_rosters: HashMap<Uuid, Vec<ExtracurricularRoster>>,
    pub achievements: HashMap<Uuid, Vec<StudentAchievement>>,
    pub subject_layouts: HashMap<Uuid, Vec<SubjectPlacementRef>>,
    pub subjects: HashMap<Uuid, SubjectSummary>,
    pub enrollments: HashMap<Uuid, EnrollmentSummary>,
    pub student_by_user: HashMap<Uuid, Uuid>,
    pub biodata: HashMap<Uuid, StudentPersonalDataSummary>,
    pub employee_by_user: HashMap<Uuid, Uuid>,
    pub employee_numbers: HashMap<Uuid, EmployeeNumbers>,
    pub profiles: HashMap<Uuid, ProfileSummary>,
    pub principal: Option<Official>,
    pub addresses: HashMap<Uuid, Value>,
    pub address_batch_calls: Arc<AtomicUsize>,
    pub max_address_batch_size: Arc<AtomicUsize>,
    pub enrollment_summary_calls: Arc<AtomicUsize>,
    pub enrollment_by_ids_calls: Arc<AtomicUsize>,
    pub enrollment_by_classroom_calls: Arc<AtomicUsize>,
    pub enrollment_search_calls: Arc<AtomicUsize>,
    pub enrollment_search_student_ids: Arc<Mutex<Vec<Uuid>>>,
    pub profile_batch_calls: Arc<AtomicUsize>,
}

struct WorldResponder {
    world: Arc<RwLock<ReportWorld>>,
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
        route_academic(&world, verb, path, &query, &body)
            .or_else(|| route_enrollments_students(&world, verb, path, &query, &body))
            .or_else(|| route_employee_profiles(&world, verb, path, &body))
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

fn by_ids<T: serde::Serialize>(known: &HashMap<Uuid, T>, body: &Value) -> ResponseTemplate {
    let ids = extract_ids(body, "ids");
    let found: Vec<_> = ids.iter().filter_map(|id| known.get(id)).collect();
    ok_json(&json!(found))
}

fn route_academic(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    route_academic_core(world, verb, path, query, body)
        .or_else(|| route_academic_extra(world, verb, path, query, body))
}

fn route_academic_core(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path == "/schedules/lessons" {
        return Some(ok_json(&json!([])));
    }
    if verb == "GET" && path == "/academic-settings/summary" {
        return Some(ok_json(&json!(world.setting)));
    }
    if verb == "GET" && path == "/semesters/active" {
        return Some(ok_json(&json!(world.active_semester)));
    }
    if verb == "GET" && path.starts_with("/semesters/") && path.ends_with("/context") {
        let id = path
            .trim_start_matches("/semesters/")
            .trim_end_matches("/context")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(&json!(world.semesters.get(&id))));
    }
    if verb == "POST" && path == "/semesters/by-ids" {
        return Some(by_ids(&world.semesters, body));
    }
    if verb == "POST" && path == "/classrooms/by-ids" {
        return Some(by_ids(&world.classrooms, body));
    }
    if verb == "GET" && path == "/classrooms/supervises" {
        let key = (
            parse_q(query, "employeeId")?,
            parse_q(query, "classroomId")?,
            parse_q(query, "semesterId")?,
        );
        let ok = world.supervises.get(&key).copied().unwrap_or(false);
        return Some(ok_json(&json!({ "supervises": ok })));
    }
    None
}

fn route_academic_extra(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/classrooms/") && path.ends_with("/context") {
        let cls = path
            .trim_start_matches("/classrooms/")
            .trim_end_matches("/context")
            .parse::<Uuid>()
            .ok()?;
        let sem = parse_q(query, "semesterId")?;
        let supervisor = world.homeroom_supervisors.get(&(cls, sem)).map(|sup| {
            json!({
                "employeeId": sup.employee_id,
                "employee": { "userId": sup.user_id }
            })
        });
        return Some(ok_json(
            &json!({ "classroom": { "id": cls }, "supervisor": supervisor }),
        ));
    }
    if verb == "POST" && path == "/teaching-assignments/by-ids" {
        return Some(by_ids(&world.teaching_assignments, body));
    }
    if verb == "GET" && path == "/teaching-assignments/by-classroom" {
        let classroom = parse_q(query, "classroomId")?;
        let all = world.teaching_assignments.values();
        let list: Vec<_> = all.filter(|a| a.classroom_id == classroom).collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/curriculum-subjects/passing-scores" {
        return Some(ok_json(&json!(world.passing_scores)));
    }
    if verb == "GET" && path == "/extracurriculars/rosters" {
        let sem = parse_q(query, "semesterId")?;
        let list = world
            .extracurricular_rosters
            .get(&sem)
            .cloned()
            .unwrap_or_default();
        return Some(ok_json(&json!(list)));
    }
    route_academic_curriculum(world, verb, path, body)
}

fn route_academic_curriculum(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "POST" && path == "/achievements/by-enrollments" {
        let sem = body
            .get("semesterId")
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<Uuid>().ok())?;
        let ids = extract_ids(body, "enrollmentIds");
        let list: Vec<_> = world
            .achievements
            .get(&sem)
            .into_iter()
            .flatten()
            .filter(|row| ids.contains(&row.enrollment_id))
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path.starts_with("/subject-layouts/by-grade/") {
        let grade = path
            .trim_start_matches("/subject-layouts/by-grade/")
            .parse::<Uuid>()
            .ok()?;
        let list = world
            .subject_layouts
            .get(&grade)
            .cloned()
            .unwrap_or_default();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/subjects/by-ids" {
        return Some(by_ids(&world.subjects, body));
    }
    None
}

fn route_enrollments_students(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/student-enrollments/summary/") {
        world
            .enrollment_summary_calls
            .fetch_add(1, Ordering::SeqCst);
        let id = path
            .trim_start_matches("/student-enrollments/summary/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(&json!(world.enrollments.get(&id))));
    }
    if verb == "POST" && path == "/student-enrollments/by-ids" {
        world.enrollment_by_ids_calls.fetch_add(1, Ordering::SeqCst);
        return Some(by_ids(&world.enrollments, body));
    }
    if verb == "GET" && path.starts_with("/student-enrollments/active/by-student/") {
        let stu = path
            .trim_start_matches("/student-enrollments/active/by-student/")
            .parse::<Uuid>()
            .ok()?;
        let sem = parse_q(query, "semesterId");
        let found = world
            .enrollments
            .values()
            .find(|e| e.student_id == stu && sem.is_none_or(|s| e.semester_id == s))
            .cloned();
        return Some(ok_json(&json!(found)));
    }
    if verb == "GET" && path.starts_with("/student-enrollments/by-classroom/") {
        world
            .enrollment_by_classroom_calls
            .fetch_add(1, Ordering::SeqCst);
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
    route_enrollments_search_and_students(world, verb, path, body)
}

fn route_enrollment_search(world: &ReportWorld, body: &Value) -> ResponseTemplate {
    world.enrollment_search_calls.fetch_add(1, Ordering::SeqCst);
    let student_id = body
        .get("studentId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    if let (Some(sid), Ok(mut guard)) = (student_id, world.enrollment_search_student_ids.lock()) {
        guard.push(sid);
    }
    let classroom_id = body
        .get("classroomId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    let semester_id = body
        .get("semesterId")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok());
    if student_id.is_none() && classroom_id.is_none() && semester_id.is_none() {
        return ResponseTemplate::new(400).set_body_json(json!({
            "statusCode": 400,
            "message": "At least one of studentId, classroomId or semesterId is required"
        }));
    }
    let list: Vec<_> = world
        .enrollments
        .values()
        .filter(|e| {
            student_id.is_none_or(|s| e.student_id == s)
                && classroom_id.is_none_or(|c| e.classroom_id == c)
                && semester_id.is_none_or(|m| e.semester_id == m)
        })
        .cloned()
        .collect();
    ok_json(&json!(list))
}

fn route_enrollments_search_and_students(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "POST" && path == "/student-enrollments/search" {
        return Some(route_enrollment_search(world, body));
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
    if verb == "POST" && path == "/students/personal-data/by-ids" {
        return Some(by_ids(&world.biodata, body));
    }
    None
}

fn route_employee_profiles(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/employees/by-user/") && path.ends_with("/numbers") {
        let uid = path
            .trim_start_matches("/employees/by-user/")
            .trim_end_matches("/numbers")
            .parse::<Uuid>()
            .ok()?;
        let nums = world
            .employee_numbers
            .get(&uid)
            .cloned()
            .unwrap_or_default();
        return Some(ok_json(&json!(nums)));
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
    route_profiles_and_addresses(world, verb, path, body)
}

fn route_profiles_and_addresses(
    world: &ReportWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if path == "/school-units/profile" {
        return Some(ok_json(&json!({
            "name": "MTs Persis 241 Al-Ikhlash",
            "address": "Jl. Raya Cisurupan No. 1, Garut, 44163"
        })));
    }
    if verb == "POST" && path == "/profiles/by-ids" {
        world.profile_batch_calls.fetch_add(1, Ordering::SeqCst);
        let list: Vec<_> = extract_ids(body, "userIds")
            .iter()
            .filter_map(|id| world.profiles.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path == "/employees/officials" {
        return Some(ok_json(&json!(world.principal.iter().collect::<Vec<_>>())));
    }
    if verb == "POST" && path == "/addresses/by-user-ids" {
        let ids = extract_ids(body, "userIds");
        world.address_batch_calls.fetch_add(1, Ordering::SeqCst);
        world
            .max_address_batch_size
            .fetch_max(ids.len(), Ordering::SeqCst);
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.addresses.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    None
}

pub(crate) struct TestCtx {
    pub app: Router,
    pub world: Arc<RwLock<ReportWorld>>,
    pub audit: Arc<MockAuditLogClient>,
    pub _server: MockServer,
}

pub(crate) async fn setup_app(
    pool: PgPool,
    world: ReportWorld,
    identity: MockIdentityPort,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    let shared = Arc::new(RwLock::new(world));
    Mock::given(header("x-provisioning-token", PROVISIONING_TOKEN))
        .respond_with(WorldResponder {
            world: Arc::clone(&shared),
        })
        .mount(&server)
        .await;
    let audit = Arc::new(MockAuditLogClient::new());
    let mut state = build_single_server_state(pool, &server.uri(), Arc::new(identity))?;
    state.audit_log = Arc::clone(&audit) as _;
    Ok(TestCtx {
        app: build_router(state),
        world: shared,
        audit,
        _server: server,
    })
}

pub(crate) fn register_semester(
    world: &mut ReportWorld,
    sem_id: Uuid,
    ay_id: Uuid,
    type_name: &str,
    year_name: &str,
    active: bool,
) {
    let semester = SemesterContext {
        id: sem_id,
        academic_year_id: ay_id,
        type_name: Some(type_name.to_owned()),
        academic_year_name: Some(year_name.to_owned()),
        ..SemesterContext::default()
    };
    world.semesters.insert(sem_id, semester.clone());
    if active {
        world.active_semester = Some(semester);
    }
}

pub(crate) fn make_classroom(
    id: Uuid,
    code: &str,
    name: &str,
    grade_id: Uuid,
    grade_level: i32,
    grade_name: &str,
) -> ClassroomDetail {
    ClassroomDetail {
        id,
        code: code.to_owned(),
        name: Some(name.to_owned()),
        grade_id,
        grade_level: Some(grade_level),
        grade_name: Some(grade_name.to_owned()),
        ..ClassroomDetail::default()
    }
}

pub(crate) fn make_enrollment(
    id: Uuid,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    user_id: Uuid,
    name: &str,
    nis: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id,
        student_id,
        classroom_id,
        semester_id,
        status: Some("ACTIVE".to_owned()),
        student_user_id: Some(user_id),
        student_nis: Some(nis.to_owned()),
        student_nisn: Some(format!("00{nis}")),
        student_gender: Some("MALE".to_owned()),
        student_name: Some(name.to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

pub(crate) fn make_assignment(
    id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    grade_and_ay: (Uuid, Uuid),
    subject_name: &str,
    passing_score: Option<i32>,
) -> TeachingAssignmentDetail {
    TeachingAssignmentDetail {
        id,
        employee_id: Uuid::new_v4(),
        classroom_id,
        subject_id,
        semester_id,
        subject_code: Some("SUB".to_owned()),
        subject_name: subject_name.to_owned(),
        classroom_code: "7A".to_owned(),
        classroom_name: Some("Kelas 7A".to_owned()),
        classroom_grade_id: grade_and_ay.0,
        classroom_academic_year_id: grade_and_ay.1,
        passing_score,
        employee_user_id: None,
    }
}

pub(crate) fn make_profile(user_id: Uuid, name: &str, gender: &str) -> ProfileSummary {
    ProfileSummary {
        user_id,
        username: format!("u-{user_id}"),
        is_active: true,
        name: name.to_owned(),
        gender: gender.to_owned(),
        nik: "3201010101010001".to_owned(),
        avatar_storage_key: None,
        birth_place: "Bandung".to_owned(),
        birth_date: "2012-05-10".to_owned(),
        email: None,
        phone: Some("08123456789".to_owned()),
        religion_name: Some("Islam".to_owned()),
    }
}

pub(crate) fn make_address_wire(user_id: Uuid, street: &str) -> Value {
    json!({
        "userId": user_id,
        "addresses": [{
            "street": street,
            "rt": "01",
            "rw": "02",
            "village": "Cibiru",
            "district": "Cibiru",
            "city": "Bandung",
            "province": "Jawa Barat",
            "postalCode": "40614",
            "isPrimary": true
        }]
    })
}

pub(crate) async fn seed_submission(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
    rows: &[(Uuid, f64, Option<&str>)],
) -> Result<(), sqlx::Error> {
    let item_id = Uuid::new_v4();
    let json_rows: Vec<Value> = rows
        .iter()
        .map(|(enr_id, score, material)| {
            json!({
                "enrollmentId": enr_id,
                "assessmentItemId": item_id,
                "score": score,
                "originalScore": score,
                "adjusted": false,
                "note": null,
                "item": {
                    "name": "UH 1",
                    "type": "DAILY",
                    "weight": 1.0,
                    "maxScore": 100.0,
                    "isFinalOverride": false,
                    "material": material
                }
            })
        })
        .collect();
    sqlx::query(
        "INSERT INTO score_submissions (teaching_assignment_id, weights, rows) \
         VALUES ($1, '[]'::jsonb, $2::jsonb)",
    )
    .bind(teaching_assignment_id)
    .bind(Value::Array(json_rows))
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn seed_attendance(
    pool: &PgPool,
    enrollment_id: Uuid,
    date: Date,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO attendances (enrollment_id, date, status) VALUES ($1, $2, $3)")
        .bind(enrollment_id)
        .bind(jiff_sqlx::Date::from(date))
        .bind(status)
        .execute(pool)
        .await?;
    Ok(())
}

pub(crate) async fn get(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::GET, uri, token, None, None).await
}

pub(crate) async fn post(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::POST, uri, token, None, Some(body)).await
}

pub(crate) async fn put(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::PUT, uri, token, None, Some(body)).await
}

pub(crate) async fn patch(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::PATCH, uri, token, None, body).await
}

pub(crate) async fn delete(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::DELETE, uri, token, None, None).await
}
