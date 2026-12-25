#![allow(dead_code, reason = "shared helpers for homeroom tests")]

use std::collections::HashMap;
use std::sync::Arc;

use assessment_service::app::build_router;
use assessment_service::platform::academic_lookup::{
    AcademicSettingSummary, ActiveSemester, ClassroomSummary, ResolvedPassingScore,
    SemesterSummary, SemesterTypeCode, StudentAchievement, SubjectNameRef, SubjectPlacementRef,
    SupervisedClassroom, TeachingAssignmentDetail,
};
use assessment_service::platform::enrollment_lookup::EnrollmentSummary;
use assessment_service::platform::profile_lookup::ProfileSummary;
use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::RwLock;
use uuid::Uuid;
use wiremock::matchers::header;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::common::{MockIdentityPort, PROVISIONING_TOKEN, build_single_server_state, send_json};

#[derive(Default, Clone)]
pub struct HomeroomWorld {
    pub setting: Option<AcademicSettingSummary>,
    pub active_semester: Option<ActiveSemester>,
    pub semesters: HashMap<Uuid, SemesterSummary>,
    pub semester_academic_year: HashMap<Uuid, Uuid>,
    pub academic_year_classrooms: HashMap<Uuid, Vec<SupervisedClassroom>>,
    pub classrooms: HashMap<Uuid, ClassroomSummary>,
    pub supervised_by_employee: HashMap<(Uuid, Uuid), Vec<SupervisedClassroom>>,
    pub teaching_assignments: HashMap<Uuid, TeachingAssignmentDetail>,
    pub passing_scores: Vec<ResolvedPassingScore>,
    pub achievements: HashMap<Uuid, Vec<StudentAchievement>>,
    pub subject_layouts: HashMap<Uuid, Vec<SubjectPlacementRef>>,
    pub subjects: HashMap<Uuid, SubjectNameRef>,
    pub enrollments: HashMap<Uuid, EnrollmentSummary>,
    pub employee_by_user: HashMap<Uuid, Uuid>,
    pub profiles: HashMap<Uuid, ProfileSummary>,
}

struct WorldResponder {
    world: Arc<RwLock<HomeroomWorld>>,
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
        route_semesters_settings(&world, verb, path)
            .or_else(|| route_classrooms(&world, verb, path, &query, &body))
            .or_else(|| route_assignments_subjects(&world, verb, path, &query, &body))
            .or_else(|| route_people_enrollments(&world, verb, path, &query, &body))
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

fn route_semesters_settings(
    world: &HomeroomWorld,
    verb: &str,
    path: &str,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path == "/academic-settings/summary" {
        return Some(ok_json(&json!(world.setting)));
    }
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
    None
}

fn route_classrooms(
    world: &HomeroomWorld,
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

fn route_assignments_subjects(
    world: &HomeroomWorld,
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
            .teaching_assignments
            .values()
            .find(|a| a.classroom_id == cls && a.subject_id == sub && a.semester_id == sem)
            .map(|a| json!({ "id": a.id }));
        return Some(ok_json(&found.unwrap_or(Value::Null)));
    }
    if verb == "GET" && path == "/teaching-assignments/by-employee" {
        let emp = parse_q(query, "employeeId")?;
        let sem = parse_q(query, "semesterId")?;
        let list: Vec<_> = world
            .teaching_assignments
            .values()
            .filter(|a| a.employee_id == emp && a.semester_id == sem)
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path == "/teaching-assignments/by-classroom" {
        let cls = parse_q(query, "classroomId")?;
        let sem = parse_q(query, "semesterId")?;
        let list: Vec<_> = world
            .teaching_assignments
            .values()
            .filter(|a| a.classroom_id == cls && a.semester_id == sem)
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "POST" && path == "/teaching-assignments/by-ids" {
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.teaching_assignments.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    route_curriculum_and_layout(world, verb, path, body)
}

fn collect_by_ids<V: Clone>(map: &HashMap<Uuid, V>, body: &Value, key: &str) -> Vec<V> {
    extract_ids(body, key)
        .iter()
        .filter_map(|id| map.get(id).cloned())
        .collect()
}

fn route_achievements_by_enrollments(
    world: &HomeroomWorld,
    body: &Value,
) -> Option<ResponseTemplate> {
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
    Some(ok_json(&json!(list)))
}

fn route_curriculum_and_layout(
    world: &HomeroomWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "POST" && path == "/curriculum-subjects/passing-scores" {
        return Some(ok_json(&json!(world.passing_scores)));
    }
    if verb == "POST" && path == "/achievements/by-enrollments" {
        return route_achievements_by_enrollments(world, body);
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
        return Some(ok_json(&json!(collect_by_ids(
            &world.subjects,
            body,
            "ids"
        ))));
    }
    if verb == "POST" && path == "/semesters/by-ids" {
        return Some(ok_json(&json!(collect_by_ids(
            &world.semesters,
            body,
            "ids"
        ))));
    }
    if verb == "GET" && path == "/extracurriculars/rosters" {
        return Some(ok_json(&json!([])));
    }
    if verb == "GET" && path.starts_with("/classrooms/") && path.ends_with("/context") {
        return Some(ok_json(&json!({ "classroomSupervisors": [] })));
    }
    None
}

fn route_classroom_enrollments(
    world: &HomeroomWorld,
    path: &str,
    query: &HashMap<String, String>,
) -> Option<ResponseTemplate> {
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
    Some(ok_json(&json!(list)))
}

fn route_people_enrollments(
    world: &HomeroomWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/employees/by-user/") && path.ends_with("/numbers") {
        return Some(ok_json(&json!({ "nip": null, "nuptk": null })));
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
    if verb == "POST" && path == "/profiles/batch" {
        return Some(ok_json(&json!(collect_by_ids(
            &world.profiles,
            body,
            "userIds"
        ))));
    }
    if verb == "GET" && path.starts_with("/profiles/by-role/") {
        return Some(ok_json(&json!([])));
    }
    if verb == "POST"
        && (path == "/addresses/by-user-ids"
            || path == "/students/personal-data/by-ids"
            || path == "/student-enrollments/search")
    {
        return Some(ok_json(&json!([])));
    }
    if verb == "POST" && path == "/student-enrollments/by-ids" {
        return Some(ok_json(&json!(collect_by_ids(
            &world.enrollments,
            body,
            "ids"
        ))));
    }
    if verb == "GET" && path.starts_with("/student-enrollments/by-classroom/") {
        return route_classroom_enrollments(world, path, query);
    }
    None
}

pub struct TestCtx {
    pub app: Router,
    pub world: Arc<RwLock<HomeroomWorld>>,
    pub server: MockServer,
}

pub async fn setup_app(
    pool: PgPool,
    world: HomeroomWorld,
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
    let state = build_single_server_state(pool, &server.uri(), Arc::new(identity))?;
    Ok(TestCtx {
        app: build_router(state),
        world: shared,
        server,
    })
}

pub fn register_semester(
    world: &mut HomeroomWorld,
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
    name: &str,
    grade_id: Uuid,
) -> (ClassroomSummary, SupervisedClassroom) {
    let summary = ClassroomSummary {
        id,
        code: Some(code.to_owned()),
        name: Some(name.to_owned()),
        grade_id: Some(grade_id),
        grade_level: Some(7),
        grade_name: Some("Kelas 7".to_owned()),
    };
    let supervised = SupervisedClassroom {
        id,
        code: code.to_owned(),
        name: Some(name.to_owned()),
        grade_id: Some(grade_id),
        grade_name: Some("Kelas 7".to_owned()),
        grade_level: Some(7),
    };
    (summary, supervised)
}

pub fn make_enrollment(
    id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    user_id: Uuid,
    name: &str,
    nis: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id,
        student_id: Uuid::new_v4(),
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

pub fn make_profile(user_id: Uuid, name: &str, gender: &str, birth_place: &str) -> ProfileSummary {
    ProfileSummary {
        user_id,
        username: format!("id-{user_id}"),
        is_active: true,
        name: name.to_owned(),
        gender: gender.to_owned(),
        nik: "3201010101010001".to_owned(),
        avatar_storage_key: None,
        birth_place: birth_place.to_owned(),
        birth_date: "2012-05-10".to_owned(),
        email: None,
        phone: None,
        religion_name: Some("Islam".to_owned()),
    }
}

pub async fn get(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::GET, uri, token, None, None).await
}

pub async fn post_empty(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::POST, uri, token, None, None).await
}

pub async fn put(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::PUT, uri, token, None, Some(body)).await
}
