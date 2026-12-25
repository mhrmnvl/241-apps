mod common;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use assessment_service::app::build_router;
use assessment_service::openapi::build_openapi_document;
use assessment_service::platform::academic_lookup::{
    ActiveSemester, ClassroomSummary, SemesterTypeCode, TeachingAssignmentDetail,
};
use assessment_service::platform::enrollment_lookup::EnrollmentSummary;
use axum::Router;
use axum::http::{Method, StatusCode};
use common::{
    MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state, send_json,
};
use jiff::Timestamp;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::RwLock;
use uuid::Uuid;
use wiremock::matchers::{header, method};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

#[derive(Default, Clone)]
struct ExamWorld {
    active_semester: Option<ActiveSemester>,
    assignments: Vec<TeachingAssignmentDetail>,
    classrooms: HashMap<Uuid, ClassroomSummary>,
    enrollments: HashMap<Uuid, EnrollmentSummary>,
    employee_by_user: HashMap<Uuid, Uuid>,
    fail_classrooms: Arc<AtomicBool>,
    fail_enrollments: Arc<AtomicBool>,
}

struct ExamWorldResponder {
    world: Arc<RwLock<ExamWorld>>,
}

impl Respond for ExamWorldResponder {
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
        route_academic(&world, req.method.as_str(), path, &query, &body)
            .or_else(|| route_employee_enrollment(&world, req.method.as_str(), path, &query, &body))
            .unwrap_or_else(|| ResponseTemplate::new(404))
    }
}

fn route_academic(
    world: &ExamWorld,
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
            .iter()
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
        let emp = parse_q(query, "employeeId");
        let exists = world
            .assignments
            .iter()
            .any(|a| a.id == id && emp.is_none_or(|e| a.employee_id == e));
        return Some(ok_json(&json!({ "exists": exists })));
    }
    if verb == "GET" && path == "/teaching-assignments/by-employee" {
        let emp = parse_q(query, "employeeId")?;
        let sem = parse_q(query, "semesterId")?;
        let list: Vec<_> = world
            .assignments
            .iter()
            .filter(|a| a.employee_id == emp && a.semester_id == sem)
            .cloned()
            .collect();
        return Some(ok_json(&json!(list)));
    }
    if verb == "GET" && path == "/semesters/active" {
        return Some(ok_json(&json!(world.active_semester)));
    }
    if verb == "POST" && path == "/classrooms/by-ids" {
        if world.fail_classrooms.load(Ordering::SeqCst) {
            return Some(ResponseTemplate::new(500));
        }
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.classrooms.get(id).cloned())
            .collect();
        return Some(ok_json(&json!(list)));
    }
    None
}

fn route_employee_enrollment(
    world: &ExamWorld,
    verb: &str,
    path: &str,
    query: &HashMap<String, String>,
    body: &Value,
) -> Option<ResponseTemplate> {
    if verb == "GET" && path.starts_with("/employees/by-user/") {
        let uid = path
            .trim_start_matches("/employees/by-user/")
            .parse::<Uuid>()
            .ok()?;
        return Some(ok_json(
            &json!({ "employeeId": world.employee_by_user.get(&uid) }),
        ));
    }
    if verb == "POST" && path == "/student-enrollments/by-ids" {
        if world.fail_enrollments.load(Ordering::SeqCst) {
            return Some(ResponseTemplate::new(500));
        }
        let ids = extract_ids(body, "ids");
        let list: Vec<_> = ids
            .iter()
            .filter_map(|id| world.enrollments.get(id).cloned())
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

struct TestCtx {
    app: Router,
    pool: PgPool,
    fail_classrooms: Arc<AtomicBool>,
    fail_enrollments: Arc<AtomicBool>,
    _server: MockServer,
}

async fn setup_app(
    pool: PgPool,
    world: ExamWorld,
    identity: MockIdentityPort,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let fail_classrooms = Arc::clone(&world.fail_classrooms);
    let fail_enrollments = Arc::clone(&world.fail_enrollments);
    let server = MockServer::start().await;
    let shared = Arc::new(RwLock::new(world));
    for verb in ["GET", "POST"] {
        Mock::given(header("x-provisioning-token", PROVISIONING_TOKEN))
            .and(method(verb))
            .respond_with(ExamWorldResponder {
                world: Arc::clone(&shared),
            })
            .mount(&server)
            .await;
    }
    let state = build_single_server_state(pool.clone(), &server.uri(), Arc::new(identity))?;
    Ok(TestCtx {
        app: build_router(state),
        pool,
        fail_classrooms,
        fail_enrollments,
        _server: server,
    })
}

fn make_assignment(
    emp: Uuid,
    emp_user: Uuid,
    cls: Uuid,
    sub: Uuid,
    sem: Uuid,
) -> TeachingAssignmentDetail {
    TeachingAssignmentDetail {
        id: Uuid::new_v4(),
        employee_id: emp,
        classroom_id: cls,
        subject_id: sub,
        semester_id: sem,
        subject_code: Some("MTK".to_owned()),
        subject_name: "Matematika".to_owned(),
        classroom_code: "7A".to_owned(),
        classroom_name: Some("VII A".to_owned()),
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: Some(75),
        employee_user_id: Some(emp_user),
    }
}

fn make_enrollment(
    id: Uuid,
    student_id: Uuid,
    cls: Uuid,
    sem: Uuid,
    gender: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id,
        student_id,
        classroom_id: cls,
        semester_id: sem,
        status: Some("ACTIVE".to_owned()),
        student_user_id: Some(Uuid::new_v4()),
        student_nis: Some("241001".to_owned()),
        student_nisn: Some("0099887766".to_owned()),
        student_gender: Some(gender.to_owned()),
        student_name: Some("Ahmad Fauzi".to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

fn make_classroom(id: Uuid, code: &str, name: Option<&str>) -> ClassroomSummary {
    ClassroomSummary {
        id,
        code: Some(code.to_owned()),
        name: name.map(str::to_owned),
        grade_id: None,
        grade_level: Some(7),
        grade_name: Some("Kelas 7".to_owned()),
    }
}

struct ScorePayloadIds {
    session: Uuid,
    enrollment: Uuid,
    student: Uuid,
    subject: Uuid,
    grade: Uuid,
    classroom: Uuid,
    semester: Uuid,
}

fn base_score_payload(ids: &ScorePayloadIds, score: f64, graded_at: &str) -> Value {
    json!({
        "examSessionId": ids.session,
        "enrollmentId": ids.enrollment,
        "studentId": ids.student,
        "studentName": "Ahmad Fauzi",
        "studentNis": "241001",
        "subjectId": ids.subject,
        "gradeId": ids.grade,
        "classroomId": ids.classroom,
        "semesterId": ids.semester,
        "examTitle": "ASAS Matematika (Susulan)",
        "eventId": null,
        "eventName": null,
        "examType": "FINAL",
        "rawScore": 34.0,
        "maxScore": 50.0,
        "score": score,
        "gradedAt": graded_at,
    })
}

async fn post_internal(
    ctx: &TestCtx,
    prov: Option<&str>,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(
        &ctx.app,
        Method::POST,
        "/exam-scores",
        None,
        prov,
        Some(body),
    )
    .await
}

#[test]
fn openapi_registers_exam_scores_operations() -> TestResult {
    let doc = build_openapi_document();
    let json = serde_json::to_value(&doc)?;
    assert!(json.pointer("/paths/~1exam-scores/post").is_some());
    assert!(json.pointer("/paths/~1exam-scores/get").is_some());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_exam_scores_auth_validation_and_upsert(pool: PgPool) -> TestResult {
    let ids = ScorePayloadIds {
        session: Uuid::new_v4(),
        enrollment: Uuid::new_v4(),
        student: Uuid::new_v4(),
        subject: Uuid::new_v4(),
        grade: Uuid::new_v4(),
        classroom: Uuid::new_v4(),
        semester: Uuid::new_v4(),
    };
    let ctx = setup_app(pool, ExamWorld::default(), MockIdentityPort::new()).await?;
    let valid = base_score_payload(&ids, 80.0, "2026-11-03T02:00:00Z");

    assert_eq!(
        post_internal(&ctx, None, valid.clone()).await?.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        post_internal(&ctx, Some("wrong"), valid.clone()).await?.0,
        StatusCode::UNAUTHORIZED
    );

    let invalid_cases = [
        json!({ "score": -0.1 }),
        json!({ "score": 100.1 }),
        json!({ "rawScore": -1.0 }),
        json!({ "maxScore": -1.0 }),
        json!({ "examTitle": "   " }),
        json!({ "examTitle": "a".repeat(201) }),
        json!({ "studentName": "a".repeat(201) }),
        json!({ "studentNis": "a".repeat(51) }),
        json!({ "eventName": "a".repeat(151) }),
        json!({ "examType": "a".repeat(21) }),
    ];
    for patch in invalid_cases {
        let mut bad = valid.clone();
        if let (Some(dst), Some(src)) = (bad.as_object_mut(), patch.as_object()) {
            for (k, v) in src {
                dst.insert(k.clone(), v.clone());
            }
        }
        assert_eq!(
            post_internal(&ctx, Some(PROVISIONING_TOKEN), bad).await?.0,
            StatusCode::BAD_REQUEST
        );
    }

    let (st1, first) = post_internal(&ctx, Some(PROVISIONING_TOKEN), valid).await?;
    assert_eq!(st1, StatusCode::OK);
    assert_eq!(first["statusCode"], 200);
    assert_eq!(first["data"]["examSessionId"], ids.session.to_string());
    let first_id = first["data"]["id"].as_str().ok_or("missing id")?.to_owned();

    let mut updated = base_score_payload(&ids, 92.5, "2026-11-03T03:00:00Z");
    updated["rawScore"] = json!(46.25);
    let (st2, second) = post_internal(&ctx, Some(PROVISIONING_TOKEN), updated).await?;
    assert_eq!(st2, StatusCode::OK);
    assert_eq!(second["data"]["id"], first_id);
    assert_eq!(second["data"]["examSessionId"], ids.session.to_string());

    let (count, stored_score): (i64, f64) =
        sqlx::query_as("SELECT COUNT(*), MAX(score) FROM exam_scores WHERE exam_session_id = $1")
            .bind(ids.session)
            .fetch_one(&ctx.pool)
            .await?;
    assert_eq!(count, 1);
    assert!((stored_score - 92.5).abs() < 1e-6);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_exam_scores_sync_preserves_adjusted_score_on_repush(pool: PgPool) -> TestResult {
    let (teacher_user, teacher_emp) = (Uuid::new_v4(), Uuid::new_v4());
    let ids = ScorePayloadIds {
        session: Uuid::new_v4(),
        enrollment: Uuid::new_v4(),
        student: Uuid::new_v4(),
        subject: Uuid::new_v4(),
        grade: Uuid::new_v4(),
        classroom: Uuid::new_v4(),
        semester: Uuid::new_v4(),
    };
    let ta = make_assignment(
        teacher_emp,
        teacher_user,
        ids.classroom,
        ids.subject,
        ids.semester,
    );
    let ta_id = ta.id;
    let mut world = ExamWorld::default();
    world.assignments.push(ta);
    world.employee_by_user.insert(teacher_user, teacher_emp);
    world.enrollments.insert(
        ids.enrollment,
        make_enrollment(
            ids.enrollment,
            ids.student,
            ids.classroom,
            ids.semester,
            "MALE",
        ),
    );
    let identity = MockIdentityPort::new().with_user(
        "teacher",
        teacher_user,
        &["exam-scores.read", "student-scores.update"],
    );
    let ctx = setup_app(pool, world, identity).await?;

    let first_payload = base_score_payload(&ids, 68.0, "2026-11-03T02:00:00Z");
    let (st1, _) = post_internal(&ctx, Some(PROVISIONING_TOKEN), first_payload).await?;
    assert_eq!(st1, StatusCode::OK);

    let (item_id, item_name, item_type, item_max): (Uuid, String, String, f64) = sqlx::query_as(
        "SELECT id, name, type, max_score FROM assessment_items WHERE teaching_assignment_id = $1",
    )
    .bind(ta_id)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(item_name, "ASAS Matematika");
    assert_eq!(item_type, "FINAL");
    assert!((item_max - 100.0).abs() < 1e-6);

    let (adj_status, _) = send_json(
        &ctx.app,
        Method::PUT,
        "/exam-scores/adjustments",
        Some("teacher"),
        None,
        Some(json!({
            "classroomId": ids.classroom,
            "subjectId": ids.subject,
            "semesterId": ids.semester,
            "examTitle": "ASAS Matematika (Susulan)",
            "examType": "FINAL",
            "scores": [{ "studentId": ids.student, "adjustedScore": 82.0 }]
        })),
    )
    .await?;
    assert_eq!(adj_status, StatusCode::NO_CONTENT);

    let (adj_by_before, adj_at_before): (Option<Uuid>, Option<jiff_sqlx::Timestamp>) =
        sqlx::query_as(
            "SELECT adjusted_by_id, adjusted_at FROM student_scores \
         WHERE enrollment_id = $1 AND assessment_item_id = $2",
        )
        .bind(ids.enrollment)
        .bind(item_id)
        .fetch_one(&ctx.pool)
        .await?;
    assert_eq!(adj_by_before, Some(teacher_user));
    assert!(adj_at_before.is_some());

    let mut repush = base_score_payload(&ids, 74.0, "2026-11-04T02:00:00Z");
    repush["rawScore"] = json!(37.0);
    let (st2, _) = post_internal(&ctx, Some(PROVISIONING_TOKEN), repush).await?;
    assert_eq!(st2, StatusCode::OK);

    let (exam_score_val,): (f64,) =
        sqlx::query_as("SELECT score FROM exam_scores WHERE exam_session_id = $1")
            .bind(ids.session)
            .fetch_one(&ctx.pool)
            .await?;
    assert!((exam_score_val - 74.0).abs() < 1e-6);

    let (ss_score, ss_adj, ss_adj_by, ss_adj_at): (
        Option<f64>,
        Option<f64>,
        Option<Uuid>,
        Option<jiff_sqlx::Timestamp>,
    ) = sqlx::query_as(
        "SELECT score, adjusted_score, adjusted_by_id, adjusted_at FROM student_scores \
         WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(ids.enrollment)
    .bind(item_id)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(ss_score, Some(74.0));
    assert_eq!(ss_adj, Some(82.0));
    assert_eq!(ss_adj_by, Some(teacher_user));
    assert_eq!(ss_adj_at, adj_at_before);

    let midterm_ids = ScorePayloadIds {
        session: Uuid::new_v4(),
        ..ids
    };
    let mut midterm = base_score_payload(&midterm_ids, 88.0, "2026-11-05T02:00:00Z");
    midterm["examType"] = json!("MIDTERM");
    midterm["eventName"] = json!("ASTS Ganjil");
    assert_eq!(
        post_internal(&ctx, Some(PROVISIONING_TOKEN), midterm)
            .await?
            .0,
        StatusCode::OK
    );
    let (mid_type,): (String,) = sqlx::query_as(
        "SELECT type FROM assessment_items WHERE teaching_assignment_id = $1 AND name = 'ASTS Ganjil'",
    )
    .bind(ta_id)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(mid_type, "MIDTERM");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_exam_scores_succeeds_and_skips_sync_without_teaching_assignment(
    pool: PgPool,
) -> TestResult {
    let ids = ScorePayloadIds {
        session: Uuid::new_v4(),
        enrollment: Uuid::new_v4(),
        student: Uuid::new_v4(),
        subject: Uuid::new_v4(),
        grade: Uuid::new_v4(),
        classroom: Uuid::new_v4(),
        semester: Uuid::new_v4(),
    };
    let ctx = setup_app(pool, ExamWorld::default(), MockIdentityPort::new()).await?;
    let payload = base_score_payload(&ids, 75.0, "2026-11-03T02:00:00Z");
    let (status, body) = post_internal(&ctx, Some(PROVISIONING_TOKEN), payload).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["examSessionId"], ids.session.to_string());

    let (exam_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM exam_scores")
        .fetch_one(&ctx.pool)
        .await?;
    let (item_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM assessment_items")
        .fetch_one(&ctx.pool)
        .await?;
    let (score_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM student_scores")
        .fetch_one(&ctx.pool)
        .await?;
    assert_eq!((exam_count, item_count, score_count), (1, 0, 0));
    Ok(())
}

struct ListFixture {
    sem_active: Uuid,
    sem_old: Uuid,
    cls_1: Uuid,
    cls_2: Uuid,
    sub_1: Uuid,
    grade_2: Uuid,
    id_low: Uuid,
    id_high: Uuid,
    id_newest: Uuid,
}

struct SeedRowsInput {
    enr_1: Uuid,
    enr_2: Uuid,
    cls_1: Uuid,
    cls_2: Uuid,
    sub_1: Uuid,
    sem_active: Uuid,
    sem_old: Uuid,
    grade_1: Uuid,
    grade_2: Uuid,
}

struct ExamRowSeed {
    id: Uuid,
    enr: Uuid,
    sub: Uuid,
    grd: Uuid,
    cls: Uuid,
    sem: Uuid,
    score: f64,
    ts: Timestamp,
}

async fn insert_exam_row(pool: &PgPool, row: ExamRowSeed) -> TestResult {
    sqlx::query(
        "INSERT INTO exam_scores \
         (id, exam_session_id, enrollment_id, student_id, student_name, student_nis, \
          subject_id, grade_id, classroom_id, semester_id, exam_title, raw_score, max_score, score, graded_at) \
         VALUES ($1, gen_random_uuid(), $2, gen_random_uuid(), 'Ahmad', '241001', \
                 $3, $4, $5, $6, 'ASAS', 8, 10, $7, $8)",
    )
    .bind(row.id)
    .bind(row.enr)
    .bind(row.sub)
    .bind(row.grd)
    .bind(row.cls)
    .bind(row.sem)
    .bind(row.score)
    .bind(jiff_sqlx::Timestamp::from(row.ts))
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_list_rows(
    pool: &PgPool,
    s: &SeedRowsInput,
) -> Result<(Uuid, Uuid, Uuid), Box<dyn std::error::Error>> {
    let id_low = Uuid::parse_str("00000000-0000-0000-0000-000000000001")?;
    let id_high = Uuid::parse_str("00000000-0000-0000-0000-000000000002")?;
    let id_newest = Uuid::parse_str("00000000-0000-0000-0000-000000000003")?;
    let t0 = ("2026-11-03T02:00:00Z").parse::<Timestamp>()?;
    let t1 = ("2026-11-04T02:00:00Z").parse::<Timestamp>()?;
    let (e1, e2, c1, c2) = (s.enr_1, s.enr_2, s.cls_1, s.cls_2);
    let (g1, g2, s1, s0) = (s.grade_1, s.grade_2, s.sem_active, s.sem_old);
    for (id, enr, grd, cls, sem, score, ts) in [
        (id_high, e1, g1, c1, s1, 80.0, t0),
        (id_low, e1, g1, c1, s1, 81.0, t0),
        (id_newest, e1, g1, c1, s1, 90.0, t1),
        (Uuid::new_v4(), e2, g2, c2, s1, 70.0, t1),
        (Uuid::new_v4(), e1, g1, c1, s0, 60.0, t0),
    ] {
        let seed = ExamRowSeed {
            id,
            enr,
            sub: s.sub_1,
            grd,
            cls,
            sem,
            score,
            ts,
        };
        insert_exam_row(pool, seed).await?;
    }
    Ok((id_low, id_high, id_newest))
}

fn build_list_world(
    s: &SeedRowsInput,
    teacher_user: Uuid,
    teacher_emp: Uuid,
    idle_user: Uuid,
    idle_emp: Uuid,
) -> ExamWorld {
    let mut world = ExamWorld {
        active_semester: Some(ActiveSemester {
            id: s.sem_active,
            academic_year_id: Uuid::new_v4(),
            type_code: SemesterTypeCode::Odd,
            type_name: Some("Ganjil".to_owned()),
            academic_year_name: Some("2026/2027".to_owned()),
        }),
        ..ExamWorld::default()
    };
    world.assignments.push(make_assignment(
        teacher_emp,
        teacher_user,
        s.cls_1,
        s.sub_1,
        s.sem_active,
    ));
    world.assignments.push(make_assignment(
        teacher_emp,
        teacher_user,
        s.cls_1,
        s.sub_1,
        s.sem_old,
    ));
    world.employee_by_user.insert(teacher_user, teacher_emp);
    world.employee_by_user.insert(idle_user, idle_emp);
    world
        .classrooms
        .insert(s.cls_1, make_classroom(s.cls_1, "7A", Some("VII A")));
    world
        .classrooms
        .insert(s.cls_2, make_classroom(s.cls_2, "7B", None));
    world.enrollments.insert(
        s.enr_1,
        make_enrollment(s.enr_1, Uuid::new_v4(), s.cls_1, s.sem_active, "FEMALE"),
    );
    world.enrollments.insert(
        s.enr_2,
        make_enrollment(s.enr_2, Uuid::new_v4(), s.cls_2, s.sem_active, "MALE"),
    );
    world
}

async fn seed_list_fixture(
    pool: PgPool,
) -> Result<(TestCtx, ListFixture), Box<dyn std::error::Error>> {
    let (teacher_user, teacher_emp) = (Uuid::new_v4(), Uuid::new_v4());
    let (idle_user, idle_emp) = (Uuid::new_v4(), Uuid::new_v4());
    let seed = SeedRowsInput {
        enr_1: Uuid::new_v4(),
        enr_2: Uuid::new_v4(),
        cls_1: Uuid::new_v4(),
        cls_2: Uuid::new_v4(),
        sub_1: Uuid::new_v4(),
        sem_active: Uuid::new_v4(),
        sem_old: Uuid::new_v4(),
        grade_1: Uuid::new_v4(),
        grade_2: Uuid::new_v4(),
    };
    let world = build_list_world(&seed, teacher_user, teacher_emp, idle_user, idle_emp);
    let identity = MockIdentityPort::new()
        .with_user("teacher", teacher_user, &["exam-scores.read"])
        .with_user("idle", idle_user, &["exam-scores.read"])
        .with_user("no-perm", Uuid::new_v4(), &["student-scores.read"])
        .with_user(
            "admin",
            Uuid::new_v4(),
            &["exam-scores.read", "exam-scores.read-all"],
        );
    let ctx = setup_app(pool, world, identity).await?;
    let (id_low, id_high, id_newest) = insert_list_rows(&ctx.pool, &seed).await?;
    let fx = ListFixture {
        sem_active: seed.sem_active,
        sem_old: seed.sem_old,
        cls_1: seed.cls_1,
        cls_2: seed.cls_2,
        sub_1: seed.sub_1,
        grade_2: seed.grade_2,
        id_low,
        id_high,
        id_newest,
    };
    Ok((ctx, fx))
}

#[sqlx::test(migrations = "./migrations")]
async fn get_exam_scores_scoping_enrichment_degradation_and_tie_breaker(
    pool: PgPool,
) -> TestResult {
    let (ctx, fx) = seed_list_fixture(pool).await?;

    assert_eq!(
        send_json(&ctx.app, Method::GET, "/exam-scores", None, None, None)
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send_json(
            &ctx.app,
            Method::GET,
            "/exam-scores",
            Some("no-perm"),
            None,
            None
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let (st_t, body_t) = send_json(
        &ctx.app,
        Method::GET,
        "/exam-scores",
        Some("teacher"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_t, StatusCode::OK);
    assert_eq!(
        body_t["meta"],
        json!({ "total": 3, "page": 1, "limit": 10 })
    );
    let ids_t: Vec<&str> = body_t["data"]
        .as_array()
        .ok_or("data array")?
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect();
    assert_eq!(
        ids_t,
        vec![
            fx.id_newest.to_string(),
            fx.id_low.to_string(),
            fx.id_high.to_string()
        ]
    );
    assert_eq!(body_t["data"][0]["classroomName"], "VII A");
    assert_eq!(body_t["data"][0]["studentGender"], "FEMALE");
    assert!(body_t["data"][0].get("eventId").is_some());
    assert!(body_t["data"][0].get("gradedAt").is_some());

    let (st_p2, body_p2) = send_json(
        &ctx.app,
        Method::GET,
        "/exam-scores?page=2&limit=2",
        Some("teacher"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_p2, StatusCode::OK);
    assert_eq!(
        body_p2["meta"],
        json!({ "total": 3, "page": 2, "limit": 2 })
    );
    assert_eq!(body_p2["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(body_p2["data"][0]["id"], fx.id_high.to_string());

    let (st_old, body_old) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/exam-scores?semesterId={}", fx.sem_old),
        Some("teacher"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_old, StatusCode::OK);
    assert_eq!(body_old["meta"]["total"], 1);

    let (st_idle, body_idle) = send_json(
        &ctx.app,
        Method::GET,
        "/exam-scores",
        Some("idle"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_idle, StatusCode::OK);
    assert_eq!(body_idle["meta"]["total"], 0);

    let (st_all, body_all) = send_json(
        &ctx.app,
        Method::GET,
        "/exam-scores",
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(body_all["meta"]["total"], 5);

    let (st_flt, body_flt) = send_json(
        &ctx.app,
        Method::GET,
        &format!(
            "/exam-scores?semesterId={}&gradeId={}&classroomId={}&subjectId={}",
            fx.sem_active, fx.grade_2, fx.cls_2, fx.sub_1
        ),
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_flt, StatusCode::OK);
    assert_eq!(body_flt["meta"]["total"], 1);
    assert_eq!(body_flt["data"][0]["classroomName"], "7B");
    assert_eq!(body_flt["data"][0]["studentGender"], "MALE");

    ctx.fail_classrooms.store(true, Ordering::SeqCst);
    let (st_deg_cls, deg_cls) = send_json(
        &ctx.app,
        Method::GET,
        &format!(
            "/exam-scores?classroomId={}&semesterId={}",
            fx.cls_1, fx.sem_active
        ),
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_deg_cls, StatusCode::OK);
    assert!(deg_cls["data"][0]["classroomName"].is_null());
    assert_eq!(deg_cls["data"][0]["studentGender"], "FEMALE");

    ctx.fail_classrooms.store(false, Ordering::SeqCst);
    ctx.fail_enrollments.store(true, Ordering::SeqCst);
    let (st_deg_enr, deg_enr) = send_json(
        &ctx.app,
        Method::GET,
        &format!(
            "/exam-scores?classroomId={}&semesterId={}",
            fx.cls_1, fx.sem_active
        ),
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_deg_enr, StatusCode::OK);
    assert_eq!(deg_enr["data"][0]["classroomName"], "VII A");
    assert!(deg_enr["data"][0]["studentGender"].is_null());
    Ok(())
}

async fn seed_blank_event_ctx(
    pool: PgPool,
) -> Result<(TestCtx, ScorePayloadIds, Uuid), Box<dyn std::error::Error>> {
    let (teacher_user, teacher_emp) = (Uuid::new_v4(), Uuid::new_v4());
    let ids = ScorePayloadIds {
        session: Uuid::new_v4(),
        enrollment: Uuid::new_v4(),
        student: Uuid::new_v4(),
        subject: Uuid::new_v4(),
        grade: Uuid::new_v4(),
        classroom: Uuid::new_v4(),
        semester: Uuid::new_v4(),
    };
    let ta = make_assignment(
        teacher_emp,
        teacher_user,
        ids.classroom,
        ids.subject,
        ids.semester,
    );
    let ta_id = ta.id;
    let mut world = ExamWorld::default();
    world.assignments.push(ta);
    world.employee_by_user.insert(teacher_user, teacher_emp);
    world.enrollments.insert(
        ids.enrollment,
        make_enrollment(
            ids.enrollment,
            ids.student,
            ids.classroom,
            ids.semester,
            "MALE",
        ),
    );
    let identity = MockIdentityPort::new().with_user(
        "teacher",
        teacher_user,
        &["exam-scores.read", "student-scores.update"],
    );
    Ok((setup_app(pool, world, identity).await?, ids, ta_id))
}

#[sqlx::test(migrations = "./migrations")]
async fn post_exam_scores_blank_event_name_falls_back_to_exam_title_and_matches_adjustments(
    pool: PgPool,
) -> TestResult {
    let (ctx, ids, ta_id) = seed_blank_event_ctx(pool).await?;
    let mut ws = base_score_payload(&ids, 73.0, "2026-11-03T02:00:00Z");
    ws["eventName"] = json!("   ");
    assert_eq!(
        post_internal(&ctx, Some(PROVISIONING_TOKEN), ws).await?.0,
        StatusCode::OK
    );
    let (item_name, item_type): (String, String) =
        sqlx::query_as("SELECT name, type FROM assessment_items WHERE teaching_assignment_id = $1")
            .bind(ta_id)
            .fetch_one(&ctx.pool)
            .await?;
    assert_eq!(
        (item_name.as_str(), item_type.as_str()),
        ("ASAS Matematika", "FINAL")
    );

    let adj_ws = format!(
        "/exam-scores/adjustments?classroomId={}&subjectId={}&semesterId={}&examTitle=ASAS%20Matematika%20(Susulan)&eventName=%20%20%20&examType=FINAL",
        ids.classroom, ids.subject, ids.semester
    );
    let (st1, body1) =
        send_json(&ctx.app, Method::GET, &adj_ws, Some("teacher"), None, None).await?;
    assert_eq!(
        (st1, body1["data"]["rows"][0]["originalScore"].as_f64()),
        (StatusCode::OK, Some(73.0))
    );

    let mut empty = base_score_payload(&ids, 79.0, "2026-11-04T02:00:00Z");
    empty["eventName"] = json!("");
    assert_eq!(
        post_internal(&ctx, Some(PROVISIONING_TOKEN), empty)
            .await?
            .0,
        StatusCode::OK
    );
    let (item_count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM assessment_items WHERE teaching_assignment_id = $1")
            .bind(ta_id)
            .fetch_one(&ctx.pool)
            .await?;
    assert_eq!(item_count, 1);

    let adj_none = format!(
        "/exam-scores/adjustments?classroomId={}&subjectId={}&semesterId={}&examTitle=ASAS%20Matematika%20(Susulan)&examType=FINAL",
        ids.classroom, ids.subject, ids.semester
    );
    let (st2, body2) = send_json(
        &ctx.app,
        Method::GET,
        &adj_none,
        Some("teacher"),
        None,
        None,
    )
    .await?;
    assert_eq!(
        (st2, body2["data"]["rows"][0]["originalScore"].as_f64()),
        (StatusCode::OK, Some(79.0))
    );
    Ok(())
}

async fn assert_stale_adjustment_reuses_linked_item(
    ctx: &TestCtx,
    ids: &ScorePayloadIds,
    ta_id: Uuid,
) -> TestResult {
    let adj_st = send_json(
        &ctx.app,
        Method::PUT,
        "/exam-scores/adjustments",
        Some("teacher"),
        None,
        Some(json!({
            "classroomId": ids.classroom, "subjectId": ids.subject, "semesterId": ids.semester,
            "examTitle": "ASAS Matematika", "eventName": "ASAS Lama", "examType": "FINAL",
            "scores": [{ "studentId": ids.student, "adjustedScore": 85.0 }]
        })),
    )
    .await?
    .0;
    assert_eq!(adj_st, StatusCode::NO_CONTENT);
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM assessment_items WHERE teaching_assignment_id = $1",
    )
    .bind(ta_id)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(count, 1);
    let uri = format!(
        "/exam-scores/adjustments?classroomId={}&subjectId={}&semesterId={}&examTitle=ASAS%20Matematika&eventName=ASAS%20Lama&examType=FINAL",
        ids.classroom, ids.subject, ids.semester
    );
    let (get_st, body) =
        send_json(&ctx.app, Method::GET, &uri, Some("teacher"), None, None).await?;
    assert_eq!(get_st, StatusCode::OK);
    assert_eq!(
        body["data"]["rows"][0]["originalScore"].as_f64(),
        Some(76.0)
    );
    assert_eq!(
        body["data"]["rows"][0]["adjustedScore"].as_f64(),
        Some(85.0)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_exam_scores_and_adjustments_link_by_exam_event_id_across_renames(
    pool: PgPool,
) -> TestResult {
    let (ctx, ids, ta_id) = seed_blank_event_ctx(pool).await?;
    let event_id = Uuid::new_v4();
    let mut first = base_score_payload(&ids, 70.0, "2026-11-03T02:00:00Z");
    first["examTitle"] = json!("ASAS Matematika");
    first["eventId"] = json!(event_id);
    first["eventName"] = json!("ASAS Lama");
    assert_eq!(
        post_internal(&ctx, Some(PROVISIONING_TOKEN), first)
            .await?
            .0,
        StatusCode::OK
    );
    let (item_id, stored_ev): (Uuid, Option<Uuid>) = sqlx::query_as(
        "SELECT id, exam_event_id FROM assessment_items WHERE teaching_assignment_id = $1",
    )
    .bind(ta_id)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(stored_ev, Some(event_id));
    sqlx::query("UPDATE assessment_items SET name = 'ASAS Edit Guru' WHERE id = $1")
        .bind(item_id)
        .execute(&ctx.pool)
        .await?;
    let mut second = base_score_payload(&ids, 76.0, "2026-11-04T02:00:00Z");
    second["examTitle"] = json!("ASAS Matematika");
    second["eventId"] = json!(event_id);
    second["eventName"] = json!("ASAS Baru");
    assert_eq!(
        post_internal(&ctx, Some(PROVISIONING_TOKEN), second)
            .await?
            .0,
        StatusCode::OK
    );
    assert_stale_adjustment_reuses_linked_item(&ctx, &ids, ta_id).await
}

#[sqlx::test(migrations = "./migrations")]
async fn post_exam_scores_identical_replay_selects_one_candidate_and_adds_no_item(
    pool: PgPool,
) -> TestResult {
    let (ctx, ids, ta_id) = seed_blank_event_ctx(pool).await?;
    for (name, item_type, is_override) in [
        ("ASAS Matematika", "MIDTERM", false),
        ("ASTS Matematika", "FINAL", false),
        ("ASAS Matematika", "FINAL", true),
    ] {
        sqlx::query(
            "INSERT INTO assessment_items \
             (teaching_assignment_id, name, type, weight, max_score, is_final_override) \
             VALUES ($1, $2, $3, 1, 100, $4)",
        )
        .bind(ta_id)
        .bind(name)
        .bind(item_type)
        .bind(is_override)
        .execute(&ctx.pool)
        .await?;
    }
    let target: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items \
         (teaching_assignment_id, name, type, weight, max_score) \
         VALUES ($1, 'ASAS Matematika', 'FINAL', 1, 100) RETURNING id",
    )
    .bind(ta_id)
    .fetch_one(&ctx.pool)
    .await?;

    let payload = base_score_payload(&ids, 68.0, "2026-11-05T02:00:00Z");
    assert_eq!(
        post_internal(&ctx, Some(PROVISIONING_TOKEN), payload.clone())
            .await?
            .0,
        StatusCode::OK
    );
    assert_eq!(
        post_internal(&ctx, Some(PROVISIONING_TOKEN), payload)
            .await?
            .0,
        StatusCode::OK
    );

    let item_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM assessment_items WHERE teaching_assignment_id = $1",
    )
    .bind(ta_id)
    .fetch_one(&ctx.pool)
    .await?;
    assert_eq!(item_count, 4);

    let scored: Vec<(Uuid, Option<f64>)> = sqlx::query_as(
        "SELECT assessment_item_id, score FROM student_scores \
         WHERE enrollment_id = $1 AND deleted_at IS NULL",
    )
    .bind(ids.enrollment)
    .fetch_all(&ctx.pool)
    .await?;
    assert_eq!(scored, vec![(target, Some(68.0))]);
    Ok(())
}
