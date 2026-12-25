use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use assessment_service::app::build_router;
use assessment_service::clients::academic_lookup::{
    AcademicSettingSummary, ClassroomDetail, SemesterContext, SupervisedClassroom,
    TeachingAssignmentDetail, TeachingLoad, TimetableLesson,
};
use assessment_service::clients::enrollment_lookup::{ClassroomEnrollmentCount, EnrollmentSummary};
use assessment_service::clients::profile_lookup::ProfileSummary;
use axum::Router;
use jiff::Timestamp;
use jiff::civil::{Date, Weekday};
use jiff::tz::TimeZone;
use platform_core::time::jakarta_tz;
use platform_core::time::today_jakarta;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::RwLock;
use uuid::Uuid;
use wiremock::matchers::{header, method};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use crate::common::{MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state};

#[derive(Default, Clone)]
pub(crate) struct CallCounters {
    pub ta_by_ids: Arc<AtomicUsize>,
    pub profile_batch: Arc<AtomicUsize>,
    pub lessons: Arc<AtomicUsize>,
    pub teaching_load: Arc<AtomicUsize>,
    pub enrolled_active: Arc<AtomicUsize>,
    pub last_enrollment_search_limit: Arc<AtomicUsize>,
}

#[derive(Default, Clone)]
pub(crate) struct DashboardsWorld {
    pub active_semester: Option<SemesterContext>,
    pub setting: Option<AcademicSettingSummary>,
    pub student_by_user: HashMap<Uuid, Uuid>,
    pub employee_by_user: HashMap<Uuid, Uuid>,
    pub enrollments: Vec<EnrollmentSummary>,
    pub classrooms: HashMap<Uuid, ClassroomDetail>,
    pub semesters: HashMap<Uuid, SemesterContext>,
    pub assignments: Vec<TeachingAssignmentDetail>,
    pub classroom_lessons: HashMap<(Uuid, String), Vec<TimetableLesson>>,
    pub employee_lessons: HashMap<(Uuid, String), Vec<TimetableLesson>>,
    pub profiles: HashMap<Uuid, ProfileSummary>,
    pub teaching_loads: HashMap<(Uuid, Uuid), TeachingLoad>,
    pub supervised_classrooms: HashMap<(Uuid, Uuid), Vec<SupervisedClassroom>>,
    pub classroom_counts: HashMap<(Uuid, Uuid), i64>,
    pub counters: CallCounters,
}

pub(crate) struct TestCtx {
    pub app: Router,
    pub counters: CallCounters,
    pub _server: MockServer,
}

struct WorldResponder {
    world: Arc<RwLock<DashboardsWorld>>,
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
        route_academic_get(&world, verb, path, &query)
            .or_else(|| route_academic_post(&world, verb, path, &body))
            .or_else(|| route_student_employee_profile(&world, verb, path, &query, &body))
            .unwrap_or_else(|| ResponseTemplate::new(404))
    }
}

fn route_academic_get(
    world: &DashboardsWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
) -> Option<ResponseTemplate> {
    if verb != "GET" {
        return None;
    }
    match path {
        "/semesters/active" => Some(ok_json(&json!(world.active_semester))),
        "/academic-settings/summary" => Some(ok_json(&json!(world.setting))),
        "/schedules/lessons" => route_lessons(world, query),
        "/teaching-assignments/load" => {
            world.counters.teaching_load.fetch_add(1, Ordering::SeqCst);
            let emp = parse_q(query, "employeeId")?;
            let sem = parse_q(query, "semesterId")?;
            let load = world
                .teaching_loads
                .get(&(emp, sem))
                .copied()
                .unwrap_or(TeachingLoad {
                    classroom_count: 0,
                    subject_count: 0,
                });
            Some(ok_json(&json!(load)))
        }
        "/classrooms/supervised" => {
            let emp = parse_q(query, "employeeId")?;
            let sem = parse_q(query, "semesterId")?;
            let list = world
                .supervised_classrooms
                .get(&(emp, sem))
                .cloned()
                .unwrap_or_default();
            Some(ok_json(&json!(list)))
        }
        "/teaching-assignments/by-employee" => {
            let emp = parse_q(query, "employeeId")?;
            let sem = parse_q(query, "semesterId")?;
            let list: Vec<_> = world
                .assignments
                .iter()
                .filter(|a| a.employee_id == emp && a.semester_id == sem)
                .cloned()
                .collect();
            Some(ok_json(&json!(list)))
        }
        _ => None,
    }
}

fn route_lessons(
    world: &DashboardsWorld,
    query: &HashMap<String, String>,
) -> Option<ResponseTemplate> {
    world.counters.lessons.fetch_add(1, Ordering::SeqCst);
    let day = query.get("day")?.clone();
    if let Some(cls) = parse_q(query, "classroomId") {
        let list = world
            .classroom_lessons
            .get(&(cls, day))
            .cloned()
            .unwrap_or_default();
        return Some(ok_json(&json!(list)));
    }
    let emp = parse_q(query, "employeeId")?;
    let list = world
        .employee_lessons
        .get(&(emp, day))
        .cloned()
        .unwrap_or_default();
    Some(ok_json(&json!(list)))
}

fn route_academic_post(
    world: &DashboardsWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb != "POST" {
        return None;
    }
    match path {
        "/teaching-assignments/by-ids" => {
            world.counters.ta_by_ids.fetch_add(1, Ordering::SeqCst);
            let ids = extract_ids(body, "ids");
            let list: Vec<_> = world
                .assignments
                .iter()
                .filter(|a| ids.contains(&a.id))
                .cloned()
                .collect();
            Some(ok_json(&json!(list)))
        }
        "/classrooms/by-ids" => {
            let ids = extract_ids(body, "ids");
            let list: Vec<_> = ids
                .iter()
                .filter_map(|id| world.classrooms.get(id).cloned())
                .collect();
            Some(ok_json(&json!(list)))
        }
        "/semesters/by-ids" => {
            let ids = extract_ids(body, "ids");
            let list: Vec<_> = ids
                .iter()
                .filter_map(|id| world.semesters.get(id).cloned())
                .collect();
            Some(ok_json(&json!(list)))
        }
        _ => None,
    }
}

fn route_student_employee_profile(
    world: &DashboardsWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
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
    if verb == "GET" && path.starts_with("/employees/by-user/") {
        let uid = path
            .trim_start_matches("/employees/by-user/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(
            &json!({ "employeeId": world.employee_by_user.get(&uid) }),
        ));
    }
    if verb == "GET" && path.starts_with("/student-enrollments/active/by-student/") {
        world
            .counters
            .enrolled_active
            .fetch_add(1, Ordering::SeqCst);
        let sid = path
            .trim_start_matches("/student-enrollments/active/by-student/")
            .parse::<Uuid>()
            .ok()?;
        let sem = parse_q(query, "semesterId");
        let found = world
            .enrollments
            .iter()
            .find(|e| e.student_id == sid && sem.is_none_or(|s| e.semester_id == s))
            .cloned();
        return Some(ok_json(&json!(found)));
    }
    route_student_profile_post(world, verb, path, body)
}

fn route_student_profile_post(
    world: &DashboardsWorld,
    verb: &str,
    path: &str,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb != "POST" {
        return None;
    }
    match path {
        "/student-enrollments/search" => {
            let sid = parse_body_uuid(body, "studentId");
            let sem = parse_body_uuid(body, "semesterId");
            if let Some(lim) = body.get("limit").and_then(Value::as_u64) {
                world
                    .counters
                    .last_enrollment_search_limit
                    .store(usize::try_from(lim).unwrap_or(0), Ordering::SeqCst);
            }
            let list: Vec<_> = world
                .enrollments
                .iter()
                .filter(|e| {
                    sid.is_none_or(|s| e.student_id == s) && sem.is_none_or(|s| e.semester_id == s)
                })
                .cloned()
                .collect();
            Some(ok_json(&json!(list)))
        }
        "/student-enrollments/count-by-classrooms" => {
            let sem = parse_body_uuid(body, "semesterId")?;
            let ids = extract_ids(body, "classroomIds");
            let list: Vec<_> =
                ids.into_iter()
                    .filter_map(|cid| {
                        world.classroom_counts.get(&(cid, sem)).map(|&count| {
                            ClassroomEnrollmentCount {
                                classroom_id: cid,
                                count,
                            }
                        })
                    })
                    .collect();
            Some(ok_json(&json!(list)))
        }
        "/profiles/by-ids" => {
            world.counters.profile_batch.fetch_add(1, Ordering::SeqCst);
            let ids = extract_ids(body, "userIds");
            let list: Vec<_> = ids
                .iter()
                .filter_map(|uid| world.profiles.get(uid).cloned())
                .collect();
            Some(ok_json(&json!(list)))
        }
        _ => None,
    }
}

fn parse_q(query: &HashMap<String, String>, key: &str) -> Option<Uuid> {
    query.get(key).and_then(|s| s.parse::<Uuid>().ok())
}

fn parse_body_uuid(body: &Value, key: &str) -> Option<Uuid> {
    body.get(key)
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok())
}

fn extract_ids(body: &Value, key: &str) -> Vec<Uuid> {
    body.get(key)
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

pub(crate) async fn setup_app_with_tz(
    pool: PgPool,
    world: DashboardsWorld,
    identity: MockIdentityPort,
    tz: TimeZone,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let counters = world.counters.clone();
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
    let mut state = build_single_server_state(pool, &server.uri(), Arc::new(identity))?;
    state.tz = tz;
    Ok(TestCtx {
        app: build_router(state),
        counters,
        _server: server,
    })
}

pub(crate) fn non_sunday_tz() -> TimeZone {
    let candidates = [
        Some(jakarta_tz()),
        TimeZone::get("Pacific/Honolulu").ok(),
        TimeZone::get("Pacific/Kiritimati").ok(),
    ];
    for tz in candidates.into_iter().flatten() {
        if today_jakarta(&tz).weekday() != Weekday::Sunday {
            return tz;
        }
    }
    jakarta_tz()
}

pub(crate) fn weekday_num(date: Date) -> i32 {
    match date.weekday() {
        Weekday::Sunday => 0,
        Weekday::Monday => 1,
        Weekday::Tuesday => 2,
        Weekday::Wednesday => 3,
        Weekday::Thursday => 4,
        Weekday::Friday => 5,
        Weekday::Saturday => 6,
    }
}

pub(crate) fn day_name(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Sunday => "SUNDAY",
        Weekday::Monday => "MONDAY",
        Weekday::Tuesday => "TUESDAY",
        Weekday::Wednesday => "WEDNESDAY",
        Weekday::Thursday => "THURSDAY",
        Weekday::Friday => "FRIDAY",
        Weekday::Saturday => "SATURDAY",
    }
}

pub(crate) fn make_semester(id: Uuid, name: &str) -> SemesterContext {
    SemesterContext {
        id,
        type_name: Some(name.to_owned()),
        academic_year_name: Some("2026/2027".to_owned()),
        ..SemesterContext::default()
    }
}

pub(crate) fn make_enrollment(id: Uuid, student: Uuid, room: Uuid, sem: Uuid) -> EnrollmentSummary {
    EnrollmentSummary {
        id,
        student_id: student,
        classroom_id: room,
        semester_id: sem,
        status: Some("ACTIVE".to_owned()),
        student_user_id: Some(Uuid::new_v4()),
        student_nis: Some("241001".to_owned()),
        student_nisn: Some("0011223344".to_owned()),
        student_gender: Some("MALE".to_owned()),
        student_name: Some("Ahmad".to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

pub(crate) fn make_classroom(id: Uuid, code: Option<&str>, name: Option<&str>) -> ClassroomDetail {
    ClassroomDetail {
        id,
        code: code.unwrap_or_default().to_owned(),
        name: name.map(str::to_owned),
        grade_id: Uuid::new_v4(),
        grade_level: Some(8),
        grade_name: Some("Kelas 8".to_owned()),
        ..ClassroomDetail::default()
    }
}

pub(crate) fn make_assignment(
    id: Uuid,
    employee: Uuid,
    classroom: Uuid,
    sem: Uuid,
    subject_name: &str,
    classroom_code: &str,
) -> TeachingAssignmentDetail {
    TeachingAssignmentDetail {
        id,
        employee_id: employee,
        classroom_id: classroom,
        subject_id: Uuid::new_v4(),
        semester_id: sem,
        subject_code: Some("SUB".to_owned()),
        subject_name: subject_name.to_owned(),
        classroom_code: classroom_code.to_owned(),
        classroom_name: Some(format!("Kelas {classroom_code}")),
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: Some(75),
        employee_user_id: None,
    }
}

pub(crate) fn make_profile(user_id: Uuid, name: &str) -> ProfileSummary {
    ProfileSummary {
        user_id,
        username: format!("id-{user_id}"),
        is_active: true,
        name: name.to_owned(),
        gender: "FEMALE".to_owned(),
        nik: "3200000000000001".to_owned(),
        avatar_storage_key: None,
        birth_place: "Garut".to_owned(),
        birth_date: "1990-01-01".to_owned(),
        email: None,
        phone: None,
        religion_name: None,
    }
}

pub(crate) async fn insert_item(
    pool: &PgPool,
    id: Uuid,
    ta_id: Uuid,
    name: &str,
    max_score: f64,
    deleted: bool,
) -> TestResult {
    let deleted_at: Option<jiff_sqlx::Timestamp> =
        deleted.then(|| jiff_sqlx::Timestamp::from(Timestamp::now()));
    sqlx::query(
        "INSERT INTO assessment_items \
         (id, teaching_assignment_id, name, type, weight, max_score, deleted_at) \
         VALUES ($1, $2, $3, 'DAILY', 1.0, $4, $5)",
    )
    .bind(id)
    .bind(ta_id)
    .bind(name)
    .bind(max_score)
    .bind(deleted_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) struct ScoreSeed {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub item_id: Uuid,
    pub score: Option<f64>,
    pub adjusted: Option<f64>,
    pub updated_at: Timestamp,
    pub deleted: bool,
}

pub(crate) async fn insert_score(pool: &PgPool, seed: ScoreSeed) -> TestResult {
    let deleted_at: Option<jiff_sqlx::Timestamp> = seed
        .deleted
        .then(|| jiff_sqlx::Timestamp::from(Timestamp::now()));
    sqlx::query(
        "INSERT INTO student_scores \
         (id, enrollment_id, assessment_item_id, score, adjusted_score, updated_at, deleted_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(seed.id)
    .bind(seed.enrollment_id)
    .bind(seed.item_id)
    .bind(seed.score)
    .bind(seed.adjusted)
    .bind(jiff_sqlx::Timestamp::from(seed.updated_at))
    .bind(deleted_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn insert_attendance(
    pool: &PgPool,
    enrollment_id: Uuid,
    schedule_id: Option<Uuid>,
    date: Date,
    status: &str,
    deleted: bool,
) -> TestResult {
    let deleted_at: Option<jiff_sqlx::Timestamp> =
        deleted.then(|| jiff_sqlx::Timestamp::from(Timestamp::now()));
    sqlx::query(
        "INSERT INTO attendances (enrollment_id, schedule_id, date, status, deleted_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(enrollment_id)
    .bind(schedule_id)
    .bind(jiff_sqlx::Date::from(date))
    .bind(status)
    .bind(deleted_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn insert_report_card(
    pool: &PgPool,
    id: Uuid,
    enrollment_id: Uuid,
    is_published: bool,
    updated_at: Timestamp,
    deleted: bool,
) -> TestResult {
    let deleted_at: Option<jiff_sqlx::Timestamp> =
        deleted.then(|| jiff_sqlx::Timestamp::from(Timestamp::now()));
    sqlx::query(
        "INSERT INTO report_cards \
         (id, enrollment_id, is_published, updated_at, deleted_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(enrollment_id)
    .bind(is_published)
    .bind(jiff_sqlx::Timestamp::from(updated_at))
    .bind(deleted_at)
    .execute(pool)
    .await?;
    Ok(())
}
