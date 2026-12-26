mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::{HttpScorePublisher, PublishOutcome, ScorePublisherPort};
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_grading::{
    ExamGradingApi, bulk_router, publish_pending_scores, router,
};
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use service_clients::assessment::ReceiveExamScoreRequest;
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::cache::TtlCache;
use service_kit::error::AppError;
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::service_client::ServiceClient;
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::{PgPool, Row};
use tokio::sync::{Notify, Semaphore};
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

struct BarrierPublisher {
    entered: Arc<Notify>,
    release: Arc<Notify>,
    armed: Mutex<bool>,
    outcome: Mutex<PublishOutcome>,
    sent: Mutex<Vec<ReceiveExamScoreRequest>>,
}

impl BarrierPublisher {
    fn new(outcome: PublishOutcome) -> Arc<Self> {
        Arc::new(Self {
            entered: Arc::new(Notify::new()),
            release: Arc::new(Notify::new()),
            armed: Mutex::new(true),
            outcome: Mutex::new(outcome),
            sent: Mutex::new(Vec::new()),
        })
    }

    fn disarm_with(&self, next: PublishOutcome) {
        if let Ok(mut guard) = self.armed.lock() {
            *guard = false;
        }
        if let Ok(mut guard) = self.outcome.lock() {
            *guard = next;
        }
    }

    fn sent_payloads(&self) -> Vec<ReceiveExamScoreRequest> {
        self.sent.lock().map_or_default(|g| g.clone())
    }
}

#[async_trait]
impl ScorePublisherPort for BarrierPublisher {
    async fn publish(&self, payload: &ReceiveExamScoreRequest) -> PublishOutcome {
        if let Ok(mut guard) = self.sent.lock() {
            guard.push(payload.clone());
        }
        let should_wait = self.armed.lock().is_ok_and(|g| *g);
        if should_wait {
            self.entered.notify_one();
            self.release.notified().await;
        }
        self.outcome
            .lock()
            .map_or(PublishOutcome::Sent, |g| g.clone())
    }
}

fn make_state(
    pool: PgPool,
    mock_uri: &str,
    publisher: Option<Arc<dyn ScorePublisherPort>>,
) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let score_publisher = publisher.unwrap_or_else(|| {
        Arc::new(HttpScorePublisher::new(
            ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3)),
            mock_uri,
        ))
    });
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
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage: Arc::new(NoopStorage),
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        employee: Arc::new(HttpEmployeeLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher,
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    })
}

fn make_app(state: ExamState) -> Router {
    router().merge(bulk_router()).with_state(state)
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

struct SeededPaper {
    package: Uuid,
    mc: Uuid,
    essay: Uuid,
    short: Uuid,
}

struct ScheduleSeed<'a> {
    package_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    kind: &'a str,
    makeup_of_id: Option<Uuid>,
    event_id: Option<Uuid>,
    exam_type: &'a str,
    created_by_id: Uuid,
}

struct SessionSeed<'a> {
    schedule_id: Uuid,
    student_id: Uuid,
    enrollment_id: Option<Uuid>,
    status: &'a str,
    raw_score: Option<f64>,
    max_score: Option<f64>,
    graded_at: Option<Timestamp>,
}

struct QuestionSeed<'a> {
    id: Uuid,
    qtype: &'a str,
    pos: i32,
    pts: f64,
    body: &'a str,
    content: Value,
}

async fn insert_paper_question(
    pool: &PgPool,
    package_id: Uuid,
    subject_id: Uuid,
    grade_id: Uuid,
    author_id: Uuid,
    user_id: Uuid,
    spec: &QuestionSeed<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO questions (id, package_id, subject_id, grade_id, author_employee_id, type, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(spec.id)
    .bind(package_id)
    .bind(subject_id)
    .bind(grade_id)
    .bind(author_id)
    .bind(spec.qtype)
    .bind(user_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO question_versions (question_id, number, body_html, content, points, created_by_id)
         VALUES ($1, 1, $2, $3, $4, $5)",
    )
    .bind(spec.id)
    .bind(spec.body)
    .bind(&spec.content)
    .bind(spec.pts)
    .bind(user_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_package_items (package_id, question_id, question_version, position)
         VALUES ($1, $2, 1, $3)",
    )
    .bind(package_id)
    .bind(spec.id)
    .bind(spec.pos)
    .execute(pool)
    .await?;
    Ok(())
}

fn default_paper_specs(mc: Uuid, essay: Uuid, short: Uuid) -> [QuestionSeed<'static>; 3] {
    [
        QuestionSeed {
            id: mc,
            qtype: "MULTIPLE_CHOICE",
            pos: 1,
            pts: 2.0,
            body: "<p>2+2?</p>",
            content: json!({
                "choices": [{"key": "A", "html": "3"}, {"key": "B", "html": "4"}],
                "answer": {"key": "B"}
            }),
        },
        QuestionSeed {
            id: essay,
            qtype: "ESSAY",
            pos: 2,
            pts: 10.0,
            body: "<p>Jelaskan</p>",
            content: json!({ "guideHtml": "<p>Rubrik</p>" }),
        },
        QuestionSeed {
            id: short,
            qtype: "SHORT_ANSWER",
            pos: 3,
            pts: 4.0,
            body: "<p>Ibu kota?</p>",
            content: json!({ "answer": { "accepted": ["jakarta_tz()"], "ignoreCase": true, "ignoreHarakat": false } }),
        },
    ]
}

async fn seed_paper(
    pool: &PgPool,
    subject_id: Uuid,
    grade_id: Uuid,
    author_id: Uuid,
    user_id: Uuid,
    title: &str,
) -> Result<SeededPaper, sqlx::Error> {
    let package = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, $2, $3, $4, 'LOCKED', $5)",
    )
    .bind(package)
    .bind(title)
    .bind(subject_id)
    .bind(grade_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    let (mc, essay, short) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    for spec in &default_paper_specs(mc, essay, short) {
        insert_paper_question(
            pool, package, subject_id, grade_id, author_id, user_id, spec,
        )
        .await?;
    }
    Ok(SeededPaper {
        package,
        mc,
        essay,
        short,
    })
}

async fn seed_schedule(pool: &PgPool, s: &ScheduleSeed<'_>) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = exam_service::shared::trunc_micros(Timestamp::now());
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, classroom_id, semester_id, event_id, starts_at, ends_at,
          duration_minutes, type, kind, makeup_of_id, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 90, $8, $9, $10, $11)",
    )
    .bind(id)
    .bind(s.package_id)
    .bind(s.classroom_id)
    .bind(s.semester_id)
    .bind(s.event_id)
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(3),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(1),
    ))
    .bind(s.exam_type)
    .bind(s.kind)
    .bind(s.makeup_of_id)
    .bind(s.created_by_id)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn seed_session(pool: &PgPool, s: &SessionSeed<'_>) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = exam_service::shared::trunc_micros(Timestamp::now());
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, enrollment_id, shuffle_seed, started_at,
          deadline, finalize_at, status, submitted_at, raw_score, max_score, graded_at)
         VALUES ($1, $2, $3, $4, $5, 'seed', $6, $7, $7, $8, $7, $9, $10, $11)",
    )
    .bind(id)
    .bind(s.schedule_id)
    .bind(s.student_id)
    .bind(Uuid::new_v4())
    .bind(s.enrollment_id)
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(2),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(1),
    ))
    .bind(s.status)
    .bind(s.raw_score)
    .bind(s.max_score)
    .bind((s.graded_at).map(jiff_sqlx::Timestamp::from))
    .execute(pool)
    .await?;
    Ok(id)
}

#[test]
fn openapi_registers_all_5_grading_operations_and_routers_merge_cleanly() -> TestResult {
    let doc = ExamGradingApi::openapi();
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
    assert_eq!(
        ops,
        vec![
            "GET /exam-grading/schedules",
            "GET /exam-grading/schedules/{scheduleId}/sessions",
            "GET /exam-grading/schedules/{scheduleId}/sessions/details",
            "GET /exam-grading/sessions/{sessionId}",
            "PATCH /exam-grading/sessions/{sessionId}/answers/{questionId}",
        ]
    );
    let _merged = router().merge(bulk_router());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn grading_endpoints_enforce_permissions_scope_makeup_superseding_and_essay_grading(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let teacher_id = Uuid::new_v4();
    let principal_id = Uuid::new_v4();
    let outsider_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let room_b = Uuid::new_v4();
    let stu1 = Uuid::new_v4();
    let stu2 = Uuid::new_v4();
    let stu3 = Uuid::new_v4();
    let (u1, u2, u3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    mount_identity(
        &server,
        "teacher",
        teacher_id,
        &["exam-grading.read", "exam-grading.grade"],
    )
    .await;
    mount_identity(
        &server,
        "principal",
        principal_id,
        &["exam-grading.read", "exam-grading.read-all"],
    )
    .await;
    mount_identity(&server, "outsider", outsider_id, &["exam-sessions.take"]).await;
    mount_semester(&server, sem_id, year_id).await;
    mount_teacher_assignments(
        &server,
        teacher_id,
        emp_id,
        sem_id,
        json!([common::teaching_assignment(subj_id, room_a, grade_id)]),
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" },
                { "id": room_b, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII B" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{room_a}")))
        .and(query_param("semesterId", sem_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": Uuid::new_v4(), "studentId": stu1, "classroomId": room_a, "semesterId": sem_id },
                { "id": Uuid::new_v4(), "studentId": stu2, "classroomId": room_a, "semesterId": sem_id },
                { "id": Uuid::new_v4(), "studentId": stu3, "classroomId": room_a, "semesterId": sem_id }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": stu1, "userId": u1, "nis": "1001" },
                { "id": stu2, "userId": u2, "nis": "1002" },
                { "id": stu3, "userId": u3, "nis": "1003" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": u1, "name": "Ani" },
                { "userId": u2, "name": "Budi" },
                { "userId": u3, "name": "Citra" }
            ]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "studentId": stu1, "number": "7-001" },
                { "studentId": stu2, "number": "7-002" },
                { "studentId": stu3, "number": "7-003" }
            ]
        })))
        .mount(&server)
        .await;

    let paper = seed_paper(
        &pool,
        subj_id,
        grade_id,
        emp_id,
        teacher_id,
        "PH Matematika",
    )
    .await?;
    let sched_a = seed_schedule(
        &pool,
        &ScheduleSeed {
            package_id: paper.package,
            classroom_id: room_a,
            semester_id: sem_id,
            kind: "REGULAR",
            makeup_of_id: None,
            event_id: None,
            exam_type: "DAILY",
            created_by_id: teacher_id,
        },
    )
    .await?;
    let sched_makeup = seed_schedule(
        &pool,
        &ScheduleSeed {
            package_id: paper.package,
            classroom_id: room_a,
            semester_id: sem_id,
            kind: "MAKEUP",
            makeup_of_id: Some(sched_a),
            event_id: None,
            exam_type: "DAILY",
            created_by_id: teacher_id,
        },
    )
    .await?;
    let sched_b = seed_schedule(
        &pool,
        &ScheduleSeed {
            package_id: paper.package,
            classroom_id: room_b,
            semester_id: sem_id,
            kind: "REGULAR",
            makeup_of_id: None,
            event_id: None,
            exam_type: "DAILY",
            created_by_id: principal_id,
        },
    )
    .await?;

    let superseded = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched_a,
            student_id: stu1,
            enrollment_id: None,
            status: "EXPIRED",
            raw_score: Some(0.0),
            max_score: Some(16.0),
            graded_at: None,
        },
    )
    .await?;
    let makeup_ses = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched_makeup,
            student_id: stu1,
            enrollment_id: None,
            status: "SUBMITTED",
            raw_score: Some(2.0),
            max_score: Some(16.0),
            graded_at: None,
        },
    )
    .await?;
    let regular_ses = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched_a,
            student_id: stu2,
            enrollment_id: None,
            status: "SUBMITTED",
            raw_score: Some(2.0),
            max_score: Some(16.0),
            graded_at: None,
        },
    )
    .await?;
    let in_progress_ses = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched_b,
            student_id: stu2,
            enrollment_id: None,
            status: "IN_PROGRESS",
            raw_score: None,
            max_score: None,
            graded_at: None,
        },
    )
    .await?;

    sqlx::query(
        "INSERT INTO exam_answers (session_id, question_id, answer, client_id, score)
         VALUES ($1, $2, '{\"key\":\"B\"}'::jsonb, 'c1', 2.0),
                ($1, $3, '{\"text\":\"uraian\"}'::jsonb, 'c2', NULL),
                ($1, $4, '{\"text\":\"Bandung\"}'::jsonb, 'c3', NULL)",
    )
    .bind(regular_ses)
    .bind(paper.mc)
    .bind(paper.essay)
    .bind(paper.short)
    .execute(&pool)
    .await?;

    let app = make_app(make_state(pool.clone(), &server.uri(), None)?);

    let (st, _) = req_json(&app, Method::GET, "/exam-grading/schedules", None, None).await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, _) = req_json(
        &app,
        Method::GET,
        "/exam-grading/schedules",
        Some("outsider"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let teacher = Some("teacher");
    let uri = "/exam-grading/schedules?category=NON_EXAM";
    let (st, list_t) = req_json(&app, Method::GET, uri, teacher, None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list_t["meta"]["total"], 2);

    let (principal, uri) = (Some("principal"), "/exam-grading/schedules");
    let (st, list_p) = req_json(&app, Method::GET, uri, principal, None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list_p["meta"]["total"], 3);

    let sessions_uri = format!("/exam-grading/schedules/{sched_a}/sessions");
    let (st, sess_list) = req_json(&app, Method::GET, &sessions_uri, teacher, None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sess_list["meta"]["total"], 3);
    let rows = sess_list["data"].as_array().ok_or("array")?;
    let stu1_row = rows
        .iter()
        .find(|r| r["studentId"] == stu1.to_string())
        .ok_or("stu1 row")?;
    assert_eq!(stu1_row["sessionId"], makeup_ses.to_string());
    assert_eq!(stu1_row["makeup"], true);
    let stu3_row = rows
        .iter()
        .find(|r| r["studentId"] == stu3.to_string())
        .ok_or("stu3 row")?;
    assert_eq!(stu3_row["sessionId"], Value::Null);

    for status in ["SUBMITTED", "EXPIRED"] {
        sqlx::query("UPDATE exam_sessions SET status = $1 WHERE id = $2")
            .bind(status)
            .bind(superseded)
            .execute(&pool)
            .await?;
        for (query, total) in [
            ("status=SUBMITTED&limit=1&page=1", 2),
            ("status=SUBMITTED&limit=1&page=2", 2),
            ("status=EXPIRED", 0),
        ] {
            let uri = format!("{sessions_uri}?{query}");
            let (_, page) = req_json(&app, Method::GET, &uri, teacher, None).await?;
            assert_eq!(page["meta"]["total"], total, "{status} {query}");
        }
    }

    let uri = format!("{sessions_uri}/details");
    let (st, details) = req_json(&app, Method::GET, &uri, teacher, None).await?;
    assert_eq!(st, StatusCode::OK);
    let detail_arr = details["data"].as_array().ok_or("details array")?;
    assert_eq!(detail_arr.len(), 2);

    let uri = format!("/exam-grading/sessions/{in_progress_ses}");
    let (st, _) = req_json(&app, Method::GET, &uri, teacher, None).await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = req_json(&app, Method::GET, &uri, principal, None).await?;
    assert_eq!(st, StatusCode::CONFLICT);

    let (st, _) = req_json(
        &app,
        Method::PATCH,
        &format!(
            "/exam-grading/sessions/{regular_ses}/answers/{}",
            paper.essay
        ),
        Some("principal"),
        Some(json!({ "score": 8 })),
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, err_mc) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-grading/sessions/{regular_ses}/answers/{}", paper.mc),
        Some("teacher"),
        Some(json!({ "score": 2 })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(err_mc["code"], "QUESTION_GRADED_AUTOMATICALLY");

    let (st, item1) = req_json(
        &app,
        Method::PATCH,
        &format!(
            "/exam-grading/sessions/{regular_ses}/answers/{}",
            paper.essay
        ),
        Some("teacher"),
        Some(json!({ "score": 7.5, "note": "cukup" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(item1["data"]["score"], 7.5);
    assert_eq!(item1["data"]["needsGrading"], false);

    let pub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM score_publications WHERE session_id = $1")
            .bind(regular_ses)
            .fetch_one(&pool)
            .await?;
    assert_eq!(pub_count, 0);

    let (st, _) = req_json(
        &app,
        Method::PATCH,
        &format!(
            "/exam-grading/sessions/{regular_ses}/answers/{}",
            paper.short
        ),
        Some("teacher"),
        Some(json!({ "score": 4.0 })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let ses_row =
        sqlx::query("SELECT status, raw_score, max_score FROM exam_sessions WHERE id = $1")
            .bind(regular_ses)
            .fetch_one(&pool)
            .await?;
    assert_eq!(ses_row.get::<String, _>("status"), "GRADED");
    assert_eq!(ses_row.get::<Option<f64>, _>("raw_score"), Some(13.5));
    assert_eq!(ses_row.get::<Option<f64>, _>("max_score"), Some(16.0));
    let pub_status: String =
        sqlx::query_scalar("SELECT status FROM score_publications WHERE session_id = $1")
            .bind(regular_ses)
            .fetch_one(&pool)
            .await?;
    assert_eq!(pub_status, "PENDING");

    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{room_a}")))
        .respond_with(ResponseTemplate::new(503))
        .with_priority(1)
        .mount(&server)
        .await;
    let (st, _) = req_json(&app, Method::GET, &sessions_uri, teacher, None).await?;
    assert!(st.is_server_error(), "{st}");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn publish_pending_scores_handles_sent_retry_backoff_and_rejected_exhaustion(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let stu_ok = Uuid::new_v4();
    let stu_retry = Uuid::new_v4();
    let stu_rej = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let paper = seed_paper(&pool, subj_id, grade_id, emp_id, user_id, "UTS Fiqih").await?;
    let sched = seed_schedule(
        &pool,
        &ScheduleSeed {
            package_id: paper.package,
            classroom_id: room_a,
            semester_id: sem_id,
            kind: "REGULAR",
            makeup_of_id: None,
            event_id: None,
            exam_type: "MIDTERM",
            created_by_id: user_id,
        },
    )
    .await?;

    let now = exam_service::shared::trunc_micros(Timestamp::now());
    let s_ok = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched,
            student_id: stu_ok,
            enrollment_id: Some(Uuid::new_v4()),
            status: "GRADED",
            raw_score: Some(12.0),
            max_score: Some(16.0),
            graded_at: Some(now),
        },
    )
    .await?;
    let s_retry = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched,
            student_id: stu_retry,
            enrollment_id: Some(Uuid::new_v4()),
            status: "GRADED",
            raw_score: Some(8.0),
            max_score: Some(16.0),
            graded_at: Some(now),
        },
    )
    .await?;
    let s_rej = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched,
            student_id: stu_rej,
            enrollment_id: Some(Uuid::new_v4()),
            status: "GRADED",
            raw_score: Some(4.0),
            max_score: Some(16.0),
            graded_at: Some(now),
        },
    )
    .await?;

    sqlx::query("INSERT INTO score_publications (session_id) VALUES ($1)")
        .bind(s_ok)
        .execute(&pool)
        .await?;

    Mock::given(method("POST"))
        .and(path("/exam-scores"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
        .expect(1)
        .mount(&server)
        .await;

    let state = make_state(pool.clone(), &server.uri(), None)?;
    assert_eq!(publish_pending_scores(&state, now).await?, 1);
    let status_ok: String =
        sqlx::query_scalar("SELECT status FROM score_publications WHERE session_id = $1")
            .bind(s_ok)
            .fetch_one(&pool)
            .await?;
    assert_eq!(status_ok, "SENT");

    let server_retry = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]
        })))
        .mount(&server_retry)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server_retry)
        .await;
    Mock::given(method("POST"))
        .and(path("/exam-scores"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server_retry)
        .await;

    sqlx::query("INSERT INTO score_publications (session_id) VALUES ($1)")
        .bind(s_retry)
        .execute(&pool)
        .await?;
    let state_retry = make_state(pool.clone(), &server_retry.uri(), None)?;
    assert_eq!(publish_pending_scores(&state_retry, now).await?, 1);
    assert_eq!(
        publish_pending_scores(&state_retry, now + SignedDuration::from_secs(60)).await?,
        0
    );
    assert_eq!(
        publish_pending_scores(&state_retry, now + SignedDuration::from_secs(120)).await?,
        1
    );
    let retry_attempts: i32 =
        sqlx::query_scalar("SELECT attempts FROM score_publications WHERE session_id = $1")
            .bind(s_retry)
            .fetch_one(&pool)
            .await?;
    assert_eq!(retry_attempts, 2);
    sqlx::query("DELETE FROM score_publications WHERE session_id = $1")
        .bind(s_retry)
        .execute(&pool)
        .await?;

    let server_rej = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]
        })))
        .mount(&server_rej)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server_rej)
        .await;
    Mock::given(method("POST"))
        .and(path("/exam-scores"))
        .respond_with(ResponseTemplate::new(422))
        .mount(&server_rej)
        .await;
    sqlx::query(
        "INSERT INTO score_publications (session_id, attempts, permanent_failures) VALUES ($1, 9, 9)",
    )
    .bind(s_rej)
    .execute(&pool)
    .await?;
    let state_rej = make_state(pool.clone(), &server_rej.uri(), None)?;
    assert_eq!(
        publish_pending_scores(&state_rej, now + SignedDuration::from_hours(2)).await?,
        1
    );
    let perm: i32 = sqlx::query_scalar(
        "SELECT permanent_failures FROM score_publications WHERE session_id = $1",
    )
    .bind(s_rej)
    .fetch_one(&pool)
    .await?;
    assert_eq!(perm, 10);
    assert_eq!(
        publish_pending_scores(&state_rej, now + SignedDuration::from_hours(5)).await?,
        0
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_regrade_during_inflight_publish_preserves_pending_cas(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let student_id = Uuid::new_v4();

    mount_identity(&server, "admin", admin_id, &["exam-grading.manage-all"]).await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;

    let paper = seed_paper(&pool, subj_id, grade_id, emp_id, admin_id, "UAS").await?;
    let sched = seed_schedule(
        &pool,
        &ScheduleSeed {
            package_id: paper.package,
            classroom_id: room_a,
            semester_id: sem_id,
            kind: "REGULAR",
            makeup_of_id: None,
            event_id: None,
            exam_type: "FINAL",
            created_by_id: admin_id,
        },
    )
    .await?;
    let t0 = exam_service::shared::trunc_micros(Timestamp::now() - SignedDuration::from_mins(5));
    let session_id = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched,
            student_id,
            enrollment_id: Some(Uuid::new_v4()),
            status: "GRADED",
            raw_score: Some(12.0),
            max_score: Some(16.0),
            graded_at: Some(t0),
        },
    )
    .await?;
    sqlx::query(
        "INSERT INTO exam_answers (session_id, question_id, answer, client_id, score, graded_at)
         VALUES ($1, $2, '{\"key\":\"B\"}'::jsonb, 'c1', 2.0, NULL),
                ($1, $3, '{\"text\":\"es\"}'::jsonb, 'c2', 6.0, $5),
                ($1, $4, '{\"text\":\"jakarta_tz()\"}'::jsonb, 'c3', 4.0, NULL)",
    )
    .bind(session_id)
    .bind(paper.mc)
    .bind(paper.essay)
    .bind(paper.short)
    .bind(jiff_sqlx::Timestamp::from(t0))
    .execute(&pool)
    .await?;
    sqlx::query("INSERT INTO score_publications (session_id) VALUES ($1)")
        .bind(session_id)
        .execute(&pool)
        .await?;

    let publisher = BarrierPublisher::new(PublishOutcome::Sent);
    let state = make_state(
        pool.clone(),
        &server.uri(),
        Some(Arc::clone(&publisher) as Arc<dyn ScorePublisherPort>),
    )?;
    let app = make_app(state.clone());

    let pub_state = state.clone();
    let t1 = exam_service::shared::trunc_micros(Timestamp::now());
    let handle = tokio::spawn(async move { publish_pending_scores(&pub_state, t1).await });

    tokio::time::timeout(Duration::from_secs(5), publisher.entered.notified()).await?;

    let (st, _) = req_json(
        &app,
        Method::PATCH,
        &format!(
            "/exam-grading/sessions/{session_id}/answers/{}",
            paper.essay
        ),
        Some("admin"),
        Some(json!({ "score": 9.0, "note": "revisi nilai" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    publisher.release.notify_one();
    assert_eq!(handle.await??, 1);

    let pub_row = sqlx::query(
        "SELECT status, sent_at, attempts FROM score_publications WHERE session_id = $1",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(pub_row.get::<String, _>("status"), "PENDING");
    assert!(
        pub_row
            .get::<Option<jiff_sqlx::Timestamp>, _>("sent_at")
            .is_none()
    );
    assert_eq!(pub_row.get::<i32, _>("attempts"), 0);

    publisher.disarm_with(PublishOutcome::Sent);
    assert_eq!(
        publish_pending_scores(&state, exam_service::shared::trunc_micros(Timestamp::now()))
            .await?,
        1
    );
    let after_row =
        sqlx::query("SELECT status, sent_at FROM score_publications WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(after_row.get::<String, _>("status"), "SENT");
    assert!(
        after_row
            .get::<Option<jiff_sqlx::Timestamp>, _>("sent_at")
            .is_some()
    );
    let payloads = publisher.sent_payloads();
    assert_eq!(payloads.len(), 2);
    assert_eq!(payloads[0].raw_score, 12.0);
    assert_eq!(payloads[1].raw_score, 15.0);

    sqlx::query(
        "UPDATE score_publications SET status = 'PENDING', attempts = 0, sent_at = NULL, last_attempt_at = NULL WHERE session_id = $1",
    )
    .bind(session_id)
    .execute(&pool)
    .await?;
    let retry_pub = BarrierPublisher::new(PublishOutcome::Retry("down".to_owned()));
    let retry_state = make_state(
        pool.clone(),
        &server.uri(),
        Some(Arc::clone(&retry_pub) as Arc<dyn ScorePublisherPort>),
    )?;
    let retry_app = make_app(retry_state.clone());
    let retry_task_state = retry_state.clone();
    let retry_handle = tokio::spawn(async move {
        publish_pending_scores(
            &retry_task_state,
            exam_service::shared::trunc_micros(Timestamp::now()),
        )
        .await
    });
    tokio::time::timeout(Duration::from_secs(5), retry_pub.entered.notified()).await?;
    let (st_re, _) = req_json(
        &retry_app,
        Method::PATCH,
        &format!(
            "/exam-grading/sessions/{session_id}/answers/{}",
            paper.essay
        ),
        Some("admin"),
        Some(json!({ "score": 10.0, "note": "revisi kedua" })),
    )
    .await?;
    assert_eq!(st_re, StatusCode::OK);
    retry_pub.release.notify_one();
    assert_eq!(retry_handle.await??, 1);
    let attempts_after_race: i32 =
        sqlx::query_scalar("SELECT attempts FROM score_publications WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(attempts_after_race, 0);
    Ok(())
}

async fn wait_for_tx_lock(pool: &PgPool) -> Result<(), sqlx::Error> {
    for _ in 0..200 {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS(
                SELECT 1 FROM pg_stat_activity
                WHERE datname = current_database()
                  AND pid <> pg_backend_pid()
                  AND wait_event = 'transactionid'
            )",
        )
        .fetch_one(pool)
        .await?;
        if waiting {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn grade_answer_rejects_objective_answer_inserted_before_session_lock(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    mount_identity(&server, "admin", admin_id, &["exam-grading.manage-all"]).await;

    let paper = seed_paper(&pool, subj_id, grade_id, emp_id, admin_id, "TOCTOU").await?;
    let sched = seed_schedule(
        &pool,
        &ScheduleSeed {
            package_id: paper.package,
            classroom_id: room_a,
            semester_id: sem_id,
            kind: "REGULAR",
            makeup_of_id: None,
            event_id: None,
            exam_type: "DAILY",
            created_by_id: admin_id,
        },
    )
    .await?;
    let session_id = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched,
            student_id,
            enrollment_id: None,
            status: "SUBMITTED",
            raw_score: Some(0.0),
            max_score: Some(16.0),
            graded_at: None,
        },
    )
    .await?;

    let app = make_app(make_state(pool.clone(), &server.uri(), None)?);
    let mut tx_a = pool.begin().await?;
    let _: Uuid = sqlx::query_scalar("SELECT id FROM exam_sessions WHERE id = $1 FOR UPDATE")
        .bind(session_id)
        .fetch_one(&mut *tx_a)
        .await?;

    let app_b = app.clone();
    let url = format!("/exam-grading/sessions/{session_id}/answers/{}", paper.mc);
    let task_b = tokio::spawn(async move {
        req_json(
            &app_b,
            Method::PATCH,
            &url,
            Some("admin"),
            Some(json!({ "score": 2.0, "note": "alasan koreksi" })),
        )
        .await
        .map_err(|err| err.to_string())
    });

    wait_for_tx_lock(&pool).await?;
    sqlx::query(
        "INSERT INTO exam_answers (session_id, question_id, answer, client_id, score)
         VALUES ($1, $2, '{\"key\":\"A\"}'::jsonb, 'stu-1', 0.0)",
    )
    .bind(session_id)
    .bind(paper.mc)
    .execute(&mut *tx_a)
    .await?;
    tx_a.commit().await?;

    let (st, body) = task_b.await?.map_err(std::io::Error::other)?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "QUESTION_GRADED_AUTOMATICALLY");

    let stored_score: Option<f64> = sqlx::query_scalar(
        "SELECT score FROM exam_answers WHERE session_id = $1 AND question_id = $2",
    )
    .bind(session_id)
    .bind(paper.mc)
    .fetch_one(&pool)
    .await?;
    assert_eq!(stored_score, Some(0.0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn adjust_key_revert_deletes_publication_and_publish_skips_ungraded(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let room_a = Uuid::new_v4();
    let student_id = Uuid::new_v4();

    mount_identity(
        &server,
        "admin",
        admin_id,
        &["exam-packages.adjust-key", "exam-grading.manage-all"],
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": {} })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": room_a, "gradeId": grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;

    let paper = seed_paper(&pool, subj_id, grade_id, emp_id, admin_id, "Revert Pub").await?;
    let sched = seed_schedule(
        &pool,
        &ScheduleSeed {
            package_id: paper.package,
            classroom_id: room_a,
            semester_id: sem_id,
            kind: "REGULAR",
            makeup_of_id: None,
            event_id: None,
            exam_type: "MIDTERM",
            created_by_id: admin_id,
        },
    )
    .await?;
    let now = exam_service::shared::trunc_micros(Timestamp::now());
    let session_id = seed_session(
        &pool,
        &SessionSeed {
            schedule_id: sched,
            student_id,
            enrollment_id: Some(Uuid::new_v4()),
            status: "GRADED",
            raw_score: Some(16.0),
            max_score: Some(16.0),
            graded_at: Some(now),
        },
    )
    .await?;
    sqlx::query(
        "INSERT INTO exam_answers (session_id, question_id, answer, client_id, score, graded_at)
         VALUES ($1, $2, '{\"key\":\"B\"}'::jsonb, 'c1', 2.0, NULL),
                ($1, $3, '{\"text\":\"es\"}'::jsonb, 'c2', 10.0, $5),
                ($1, $4, '{\"text\":\"jakarta_tz()\"}'::jsonb, 'c3', 4.0, NULL)",
    )
    .bind(session_id)
    .bind(paper.mc)
    .bind(paper.essay)
    .bind(paper.short)
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(&pool)
    .await?;
    sqlx::query("INSERT INTO score_publications (session_id) VALUES ($1)")
        .bind(session_id)
        .execute(&pool)
        .await?;

    let publisher = BarrierPublisher::new(PublishOutcome::Sent);
    publisher.disarm_with(PublishOutcome::Sent);
    let state = make_state(
        pool.clone(),
        &server.uri(),
        Some(Arc::clone(&publisher) as Arc<dyn ScorePublisherPort>),
    )?;
    let app = Router::new()
        .merge(router())
        .merge(exam_service::modules::exam_packages::bulk_router())
        .with_state(state.clone());

    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!(
            "/exam-packages/{}/items/{}/adjust-key",
            paper.package, paper.short
        ),
        Some("admin"),
        Some(json!({
            "resolution": "KEY_OVERRIDE",
            "overrideContent": { "answer": { "accepted": ["Bandung"] } },
            "reason": "Revisi kunci isian singkat"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let ses_status: String = sqlx::query_scalar("SELECT status FROM exam_sessions WHERE id = $1")
        .bind(session_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(ses_status, "SUBMITTED");

    let pub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM score_publications WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(pub_count, 0);

    publish_pending_scores(&state, now).await?;
    assert_eq!(publisher.sent_payloads(), []);

    sqlx::query("INSERT INTO score_publications (session_id) VALUES ($1)")
        .bind(session_id)
        .execute(&pool)
        .await?;
    publish_pending_scores(&state, now).await?;
    assert_eq!(publisher.sent_payloads(), []);
    let stray_status: String =
        sqlx::query_scalar("SELECT status FROM score_publications WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(stray_status, "PENDING");
    Ok(())
}
