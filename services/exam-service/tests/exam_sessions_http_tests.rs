use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use exam_service::modules::exam_activities::{self, SYSTEM_ACTOR_ID, advance_activity_statuses};
use exam_service::modules::exam_sessions::{
    ExamSessionStatus, ExamSessionsApi, FinalizeAs, bulk_router, close_activity_sessions,
    finalize_due_sessions, finalize_session, router,
};
use exam_service::platform::academic::HttpAcademicLookup;
use exam_service::platform::assessment::HttpScorePublisher;
use exam_service::platform::hr::HttpHrLookup;
use exam_service::platform::identity::HttpIdentityDirectory;
use exam_service::platform::student::HttpStudentLookup;
use exam_service::platform::ttl_cache::TtlCache;
use exam_service::shared::access_code::derive_access_code;
use exam_service::shared::policy::{ExamType, default_policy};
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use tokio::sync::{Mutex, Semaphore};
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SECRET: &str = "secret-at-least-thirty-two-chars!!";
const ALLOWED_ORIGIN: &str = "https://exam.example";

#[derive(Default)]
struct MemoryStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
}

#[async_trait]
impl ObjectStoragePort for MemoryStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.objects.lock().await.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        self.objects
            .lock()
            .await
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("missing"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

fn make_state(
    pool: PgPool,
    mock_uri: &str,
    storage: Arc<dyn ObjectStoragePort>,
) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    Ok(ExamState {
        pool,
        tz: jakarta_tz(),
        access_code_secret: SECRET.to_owned(),
        allowed_origins: vec![ALLOWED_ORIGIN.to_owned()],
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
        storage,
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        hr: Arc::new(HttpHrLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher: Arc::new(HttpScorePublisher::new(
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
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
        .merge(exam_activities::router())
        .with_state(state)
}

async fn send_req(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: Option<&str>,
    extra_headers: &[(&str, &str)],
    body: Option<Value>,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method_val).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    for (k, v) in extra_headers {
        builder = builder.header(*k, *v);
    }
    let req = if let Some(val) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&val)?))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?.to_vec();
    Ok((status, headers, bytes))
}

async fn req_json(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: Option<&str>,
    extra_headers: &[(&str, &str)],
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (status, _, bytes) = send_req(app, method_val, uri, token, extra_headers, body).await?;
    let val: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, val))
}

async fn mount_identity(server: &MockServer, token: &str, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "identifier": "user@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_audit_sink(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"data": {"ok": true}})))
        .mount(server)
        .await;
}

async fn mount_student_mocks(
    server: &MockServer,
    user_id: Uuid,
    student_id: Uuid,
    enrollment_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    subject_id: Uuid,
) {
    Mock::given(method("GET"))
        .and(path(format!("/students/by-user/{user_id}")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": {"studentId": student_id}})),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/active/{student_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": enrollment_id,
                "studentId": student_id,
                "classroomId": classroom_id,
                "semesterId": semester_id
            }
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/students/by-id/{student_id}/participant-number"
        )))
        .and(query_param("semesterId", semester_id.to_string()))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": {"number": "241-001"}})),
        )
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/subjects/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": subject_id, "name": "Matematika", "code": "MTK"}]
        })))
        .mount(server)
        .await;
}

struct SeededExam {
    package: Uuid,
    semester_id: Uuid,
    subject_id: Uuid,
    classroom_id: Uuid,
    activity_id: Option<Uuid>,
    schedule_id: Uuid,
    q1_id: Uuid,
    q2_id: Uuid,
    file_id: Uuid,
}

struct SeedIds {
    author: Uuid,
    semester: Uuid,
    grade: Uuid,
    subject: Uuid,
    classroom: Uuid,
    package: Uuid,
    schedule: Uuid,
    q1: Uuid,
    q2: Uuid,
    file: Uuid,
}

async fn seed_package_and_file(pool: &PgPool, ids: &SeedIds) -> TestResult {
    sqlx::query(
        "INSERT INTO exam_files (id, storage_key, mime_type, size_bytes, original_name, uploaded_by_id)
         VALUES ($1, $2, 'image/png', 8, 'soal.png', $3)",
    )
    .bind(ids.file)
    .bind(format!("exam/questions/{}", ids.file))
    .bind(ids.author)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, 'Paket UTS Matematika', $2, $3, 'LOCKED', $4)",
    )
    .bind(ids.package)
    .bind(ids.subject)
    .bind(ids.grade)
    .bind(ids.author)
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_single_question(
    pool: &PgPool,
    ids: &SeedIds,
    emp_id: Uuid,
    idx: i32,
    qid: Uuid,
    body_html: &str,
    mc_content: &Value,
) -> TestResult {
    sqlx::query(
        "INSERT INTO questions (id, package_id, subject_id, grade_id, author_employee_id, type, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'MULTIPLE_CHOICE', $6)",
    )
    .bind(qid)
    .bind(ids.package)
    .bind(ids.subject)
    .bind(ids.grade)
    .bind(emp_id)
    .bind(ids.author)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO question_versions (question_id, number, body_html, content, points, created_by_id)
         VALUES ($1, 1, $2, $3, 5.0, $4)",
    )
    .bind(qid)
    .bind(body_html)
    .bind(mc_content)
    .bind(ids.author)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_package_items (package_id, question_id, question_version, position)
         VALUES ($1, $2, 1, $3)",
    )
    .bind(ids.package)
    .bind(qid)
    .bind(idx)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_questions(pool: &PgPool, ids: &SeedIds) -> TestResult {
    let emp_id = Uuid::new_v4();
    let mc_content = json!({
        "choices": [
            {"key": "A", "html": "<p>Satu</p>"},
            {"key": "B", "html": "<p>Dua</p>"},
            {"key": "C", "html": "<p>Tiga</p>"}
        ],
        "answer": {"key": "B"}
    });
    let body1 = format!("<p>Soal 1 <img data-file-id=\"{}\"></p>", ids.file);
    insert_single_question(pool, ids, emp_id, 1, ids.q1, &body1, &mc_content).await?;
    insert_single_question(pool, ids, emp_id, 2, ids.q2, "<p>Soal 2</p>", &mc_content).await
}

async fn seed_optional_activity(
    pool: &PgPool,
    ids: &SeedIds,
    starts_at: Timestamp,
    ends_at: Timestamp,
    duration_minutes: i32,
    policy: Option<Value>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let act_id = Uuid::new_v4();
    let policy_json = policy.unwrap_or_else(|| {
        serde_json::to_value(default_policy(ExamType::Daily)).unwrap_or(json!({}))
    });
    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, grade_id, subject_id, package_id, type, token_mode, policy,
          starts_at, ends_at, duration_minutes, delivery_mode, status, auto_status, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'DAILY', 'ROTATING', $6, $7, $8, $9, 'ONLINE', 'ACTIVE', TRUE, $10)",
    )
    .bind(act_id)
    .bind(ids.semester)
    .bind(ids.grade)
    .bind(ids.subject)
    .bind(ids.package)
    .bind(policy_json)
    .bind(jiff_sqlx::Timestamp::from(starts_at))
    .bind(jiff_sqlx::Timestamp::from(ends_at))
    .bind(duration_minutes)
    .bind(ids.author)
    .execute(pool)
    .await?;
    Ok(act_id)
}

impl SeedIds {
    fn random() -> Self {
        Self {
            author: Uuid::new_v4(),
            semester: Uuid::new_v4(),
            grade: Uuid::new_v4(),
            subject: Uuid::new_v4(),
            classroom: Uuid::new_v4(),
            package: Uuid::new_v4(),
            schedule: Uuid::new_v4(),
            q1: Uuid::new_v4(),
            q2: Uuid::new_v4(),
            file: Uuid::new_v4(),
        }
    }
}

async fn seed_exam(
    pool: &PgPool,
    starts_at: Timestamp,
    ends_at: Timestamp,
    duration_minutes: i32,
    min_submit_minutes: i32,
    policy: Option<Value>,
    with_activity: bool,
) -> Result<SeededExam, Box<dyn std::error::Error>> {
    let ids = SeedIds::random();
    seed_package_and_file(pool, &ids).await?;
    seed_questions(pool, &ids).await?;
    let activity_id = if with_activity {
        Some(
            seed_optional_activity(pool, &ids, starts_at, ends_at, duration_minutes, policy)
                .await?,
        )
    } else {
        None
    };
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at,
          duration_minutes, type, kind, activity_id, min_submit_minutes, status, created_by_id)
         VALUES ($1, $2, 'ONLINE', $3, $4, $5, $6, $7, 'DAILY', 'REGULAR', $8, $9, 'SCHEDULED', $10)",
    )
    .bind(ids.schedule)
    .bind(ids.package)
    .bind(ids.classroom)
    .bind(ids.semester)
    .bind(jiff_sqlx::Timestamp::from(starts_at))
    .bind(jiff_sqlx::Timestamp::from(ends_at))
    .bind(duration_minutes)
    .bind(activity_id)
    .bind(min_submit_minutes)
    .bind(ids.author)
    .execute(pool)
    .await?;
    Ok(SeededExam {
        package: ids.package,
        semester_id: ids.semester,
        subject_id: ids.subject,
        classroom_id: ids.classroom,
        activity_id,
        schedule_id: ids.schedule,
        q1_id: ids.q1,
        q2_id: ids.q2,
        file_id: ids.file,
    })
}

fn access_code_for_schedule(
    schedule_id: Uuid,
    activity_id: Option<Uuid>,
    now: Timestamp,
) -> String {
    let scope = match activity_id {
        Some(aid) => format!("activity:{aid}"),
        None => schedule_id.to_string(),
    };
    derive_access_code(SECRET, &scope, 0, now).code
}

fn seb_hash(url: &str, key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    hasher.update(key.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

#[test]
fn openapi_exposes_all_20_ops_and_routers_merge_without_collision() {
    let doc = ExamSessionsApi::openapi();
    let mut ops = Vec::new();
    for (p, item) in &doc.paths.paths {
        if item.get.is_some() {
            ops.push(format!("GET {p}"));
        }
        if item.post.is_some() {
            ops.push(format!("POST {p}"));
        }
        if item.put.is_some() {
            ops.push(format!("PUT {p}"));
        }
        if item.patch.is_some() {
            ops.push(format!("PATCH {p}"));
        }
        if item.delete.is_some() {
            ops.push(format!("DELETE {p}"));
        }
    }
    ops.sort();
    assert_eq!(ops.len(), 20, "expected 20 operations, got: {ops:?}");
    assert_eq!(doc.paths.paths.len(), 19);

    let _merged: Router<ExamState> = Router::new().merge(router()).merge(bulk_router());
}

#[sqlx::test(migrations = "./migrations")]
async fn student_start_me_exams_cache_invalidation_and_429_lockout(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state.clone());

    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let enrollment_id = Uuid::new_v4();
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;

    mount_identity(&server, "student-tok", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        student_id,
        enrollment_id,
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let (s1, b1) = req_json(
        &app,
        Method::GET,
        "/me/exams",
        Some("student-tok"),
        &[],
        None,
    )
    .await?;
    assert_eq!(s1, StatusCode::OK);
    assert_eq!(b1["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(b1["data"][0]["status"], "OPEN");

    let (s2, b2) = req_json(
        &app,
        Method::GET,
        "/me/exams",
        Some("student-tok"),
        &[],
        None,
    )
    .await?;
    assert_eq!(s2, StatusCode::OK);
    assert_eq!(b2["data"][0]["status"], "OPEN");

    let by_user_path = format!("/students/by-user/{user_id}");
    let hits_before = server
        .received_requests()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.url.path() == by_user_path)
        .count();
    assert_eq!(hits_before, 1);

    let start_uri = format!("/me/exams/{}/sessions", seeded.schedule_id);
    for _ in 0..5 {
        let (st, _) = req_json(
            &app,
            Method::POST,
            &start_uri,
            Some("student-tok"),
            &[],
            Some(json!({"accessCode": "AAAAAA", "deviceId": "tab-1"})),
        )
        .await?;
        assert_eq!(st, StatusCode::FORBIDDEN);
    }

    let valid_code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (st_429, body_429) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("student-tok"),
        &[],
        Some(json!({"accessCode": valid_code, "deviceId": "tab-1"})),
    )
    .await?;
    assert_eq!(st_429, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        body_429["message"],
        "Terlalu banyak percobaan. Coba lagi beberapa menit lagi"
    );

    sqlx::query("DELETE FROM exam_access_attempts WHERE schedule_id = $1 AND student_id = $2")
        .bind(seeded.schedule_id)
        .bind(student_id)
        .execute(&pool)
        .await?;

    let (st_ok, body_ok) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("student-tok"),
        &[],
        Some(json!({"accessCode": valid_code, "deviceId": "tab-1"})),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert!(body_ok["data"]["sessionId"].as_str().is_some());
    assert!(body_ok["data"]["deadline"].as_i64().is_some());
    assert!(body_ok["data"]["serverTime"].as_i64().is_some());

    let (s3, b3) = req_json(
        &app,
        Method::GET,
        "/me/exams",
        Some("student-tok"),
        &[],
        None,
    )
    .await?;
    assert_eq!(s3, StatusCode::OK);
    assert_eq!(b3["data"][0]["status"], "IN_PROGRESS");
    let hits_after = server
        .received_requests()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.url.path() == by_user_path)
        .count();
    assert!(hits_after >= 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_start_session_unique_race_same_and_different_devices(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;

    let u1 = Uuid::new_v4();
    let s1 = Uuid::new_v4();
    mount_identity(&server, "tok-1", u1, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        u1,
        s1,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let uri = format!("/me/exams/{}/sessions", seeded.schedule_id);
    let (r1, r2) = tokio::join!(
        req_json(
            &app,
            Method::POST,
            &uri,
            Some("tok-1"),
            &[],
            Some(json!({"accessCode": code, "deviceId": "dev-same"})),
        ),
        req_json(
            &app,
            Method::POST,
            &uri,
            Some("tok-1"),
            &[],
            Some(json!({"accessCode": code, "deviceId": "dev-same"})),
        ),
    );
    let (st1, b1) = r1?;
    let (st2, b2) = r2?;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(st2, StatusCode::CREATED);
    assert_eq!(b1["data"]["sessionId"], b2["data"]["sessionId"]);

    let u2 = Uuid::new_v4();
    let s2 = Uuid::new_v4();
    mount_identity(&server, "tok-2", u2, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        u2,
        s2,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;
    let (d1, d2) = tokio::join!(
        req_json(
            &app,
            Method::POST,
            &uri,
            Some("tok-2"),
            &[],
            Some(json!({"accessCode": code, "deviceId": "dev-a"})),
        ),
        req_json(
            &app,
            Method::POST,
            &uri,
            Some("tok-2"),
            &[],
            Some(json!({"accessCode": code, "deviceId": "dev-b"})),
        ),
    );
    let statuses = [d1?.0, d2?.0];
    assert_eq!(
        statuses
            .iter()
            .filter(|&&s| s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        statuses
            .iter()
            .filter(|&&s| s == StatusCode::CONFLICT)
            .count(),
        1
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn seb_vs_istiqra_deadline_and_grace_boundary_review_focus_1(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(60),
        now + SignedDuration::from_mins(60),
        60,
        0,
        None,
        false,
    )
    .await?;

    let seb_key = "a".repeat(64);
    sqlx::query(
        "INSERT INTO seb_configs (name, config_key, storage_key, active, created_by_id)
         VALUES ('Sekolah', $1, 'seb-configs/test.seb', TRUE, $2)",
    )
    .bind(&seb_key)
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;

    let seb_user = Uuid::new_v4();
    let seb_student = Uuid::new_v4();
    mount_identity(&server, "seb-tok", seb_user, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        seb_user,
        seb_student,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let start_uri = format!("/me/exams/{}/sessions", seeded.schedule_id);
    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (st_no_seb, body_no_seb) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("seb-tok"),
        &[("x-client-platform", "web")],
        Some(json!({"accessCode": code, "deviceId": "web-1"})),
    )
    .await?;
    assert_eq!(st_no_seb, StatusCode::FORBIDDEN);
    assert_eq!(body_no_seb["code"], "SEB_REQUIRED");

    let page_url = format!("{ALLOWED_ORIGIN}/my-exams/{}/token", seeded.schedule_id);
    let (st_seb, body_seb) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("seb-tok"),
        &[("x-client-platform", "web")],
        Some(json!({
            "accessCode": code,
            "deviceId": "web-1",
            "seb": {"pageUrl": page_url, "configKeyHash": seb_hash(&page_url, &seb_key)}
        })),
    )
    .await?;
    assert_eq!(st_seb, StatusCode::CREATED);
    let seb_sid = Uuid::parse_str(body_seb["data"]["sessionId"].as_str().ok_or("sid")?)?;

    sqlx::query("UPDATE exam_sessions SET deadline = $2, finalize_at = $3 WHERE id = $1")
        .bind(seb_sid)
        .bind(jiff_sqlx::Timestamp::from(
            now - SignedDuration::from_secs(30),
        ))
        .bind(jiff_sqlx::Timestamp::from(
            now + SignedDuration::from_mins(9),
        ))
        .execute(&pool)
        .await?;

    let (st_seb_single, b_seb_single) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{seb_sid}/answers"),
        Some("seb-tok"),
        &[("x-device-id", "web-1")],
        Some(json!({"questionId": seeded.q1_id, "clientId": "seb-c1", "answer": {"key": "B"}})),
    )
    .await?;
    assert_eq!(st_seb_single, StatusCode::CONFLICT);
    assert_eq!(b_seb_single["code"], "TIME_UP");

    let (st_seb_batch, b_seb_batch) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{seb_sid}/answers/batch"),
        Some("seb-tok"),
        &[("x-device-id", "web-1")],
        Some(json!({
            "answers": [{"questionId": seeded.q1_id, "clientId": "seb-c1", "answer": {"key": "B"}}]
        })),
    )
    .await?;
    assert_eq!(st_seb_batch, StatusCode::CONFLICT);
    assert_eq!(b_seb_batch["code"], "TIME_UP");

    let (st_seb_submit, b_seb_submit) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{seb_sid}/submit"),
        Some("seb-tok"),
        &[("x-device-id", "web-1")],
        Some(json!({
            "pendingAnswers": [{"questionId": seeded.q1_id, "clientId": "seb-c1", "answer": {"key": "B"}}],
            "expectedAnswerCount": 1
        })),
    )
    .await?;
    assert_eq!(st_seb_submit, StatusCode::OK);
    assert_eq!(b_seb_submit["data"]["answersStored"], true);
    assert_eq!(b_seb_submit["data"]["confirmedAnswerCount"], 1);
    assert_eq!(b_seb_submit["data"]["status"], "GRADED");
    let after_deadline_seb: bool = sqlx::query_scalar(
        "SELECT received_after_deadline FROM exam_answers WHERE session_id = $1",
    )
    .bind(seb_sid)
    .fetch_one(&pool)
    .await?;
    assert!(after_deadline_seb);

    let ist_user = Uuid::new_v4();
    let ist_student = Uuid::new_v4();
    mount_identity(&server, "ist-tok", ist_user, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        ist_user,
        ist_student,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;
    let (st_ist, b_ist) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("ist-tok"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-ist"})),
    )
    .await?;
    assert_eq!(st_ist, StatusCode::CREATED);
    let ist_sid = Uuid::parse_str(b_ist["data"]["sessionId"].as_str().ok_or("sid")?)?;

    sqlx::query("UPDATE exam_sessions SET deadline = $2, finalize_at = $3 WHERE id = $1")
        .bind(ist_sid)
        .bind(jiff_sqlx::Timestamp::from(
            now - SignedDuration::from_mins(5),
        ))
        .bind(jiff_sqlx::Timestamp::from(
            now + SignedDuration::from_mins(5),
        ))
        .execute(&pool)
        .await?;

    let (st_ist_single, b_ist_single) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{ist_sid}/answers"),
        Some("ist-tok"),
        &[("x-device-id", "tab-ist")],
        Some(json!({"questionId": seeded.q1_id, "clientId": "ist-c1", "answer": {"key": "B"}})),
    )
    .await?;
    assert_eq!(st_ist_single, StatusCode::CREATED);
    assert_eq!(b_ist_single["data"]["receivedAfterDeadline"], true);

    let (st_ist_batch, b_ist_batch) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{ist_sid}/answers/batch"),
        Some("ist-tok"),
        &[("x-device-id", "tab-ist")],
        Some(json!({
            "answers": [{"questionId": seeded.q2_id, "clientId": "ist-c2", "answer": {"key": "A"}}]
        })),
    )
    .await?;
    assert_eq!(st_ist_batch, StatusCode::OK);
    assert_eq!(
        b_ist_batch["data"]["confirmed"][0]["receivedAfterDeadline"],
        true
    );

    sqlx::query("UPDATE exam_sessions SET finalize_at = $2 WHERE id = $1")
        .bind(ist_sid)
        .bind(jiff_sqlx::Timestamp::from(
            now - SignedDuration::from_secs(5),
        ))
        .execute(&pool)
        .await?;

    let (st_past_fin, b_past_fin) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{ist_sid}/answers/batch"),
        Some("ist-tok"),
        &[("x-device-id", "tab-ist")],
        Some(json!({
            "answers": [{"questionId": seeded.q2_id, "clientId": "ist-c3", "answer": {"key": "B"}}]
        })),
    )
    .await?;
    assert_eq!(st_past_fin, StatusCode::CONFLICT);
    assert_eq!(b_past_fin["code"], "WINDOW_CLOSED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn paper_answers_batch_conflict_replay_and_session_files(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage.clone())?;
    let app = make_app(state);

    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;
    storage
        .put(
            &format!("exam/questions/{}", seeded.file_id),
            vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A],
            "image/png",
        )
        .await?;

    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    mount_identity(&server, "stu", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        student_id,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (_, started) = req_json(
        &app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule_id),
        Some("stu"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "dev-1"})),
    )
    .await?;
    let sid = Uuid::parse_str(started["data"]["sessionId"].as_str().ok_or("sid")?)?;

    let (st_q, b_q) = req_json(
        &app,
        Method::GET,
        &format!("/student-exams/{sid}/questions"),
        Some("stu"),
        &[("x-device-id", "dev-1")],
        None,
    )
    .await?;
    assert_eq!(st_q, StatusCode::OK);
    assert_eq!(b_q["data"]["questions"].as_array().map(Vec::len), Some(2));
    assert!(b_q["data"]["questions"][0].get("answer").is_none());

    let (st_file, hdrs_file, file_bytes) = send_req(
        &app,
        Method::GET,
        &format!("/student-exams/{sid}/files/{}", seeded.file_id),
        Some("stu"),
        &[("x-device-id", "dev-1")],
        None,
    )
    .await?;
    assert_eq!(st_file, StatusCode::OK);
    assert_eq!(
        hdrs_file
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        hdrs_file.get("cache-control").and_then(|v| v.to_str().ok()),
        Some("private, max-age=86400")
    );
    assert_eq!(file_bytes.len(), 8);

    let (st_missing_file, _, _) = send_req(
        &app,
        Method::GET,
        &format!("/student-exams/{sid}/files/{}", Uuid::new_v4()),
        Some("stu"),
        &[("x-device-id", "dev-1")],
        None,
    )
    .await?;
    assert_eq!(st_missing_file, StatusCode::NOT_FOUND);

    let (st_batch1, b_batch1) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/answers/batch"),
        Some("stu"),
        &[("x-device-id", "dev-1")],
        Some(json!({
            "answers": [
                {"questionId": seeded.q1_id, "clientId": "c1", "answer": {"key": "B"}},
                {"questionId": seeded.q2_id, "clientId": "c1", "answer": {"key": "A"}}
            ],
            "batteryLevel": 77,
            "isCharging": true,
            "pendingLocalCount": 1
        })),
    )
    .await?;
    assert_eq!(st_batch1, StatusCode::OK);
    assert_eq!(b_batch1["data"]["confirmedCount"], 1);
    assert_eq!(
        b_batch1["data"]["skipped"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        b_batch1["data"]["skipped"][0]["questionId"],
        seeded.q2_id.to_string()
    );

    let (st_replay, b_replay) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/answers/batch"),
        Some("stu"),
        &[("x-device-id", "dev-1")],
        Some(json!({
            "answers": [
                {"questionId": seeded.q1_id, "clientId": "c1", "answer": {"key": "B"}}
            ]
        })),
    )
    .await?;
    assert_eq!(st_replay, StatusCode::OK);
    assert_eq!(b_replay["data"]["confirmedCount"], 1);
    assert_eq!(
        b_replay["data"]["skipped"].as_array().map(Vec::len),
        Some(0)
    );

    let (st_ans, b_ans) = req_json(
        &app,
        Method::GET,
        &format!("/student-exams/{sid}/answers"),
        Some("stu"),
        &[("x-device-id", "dev-1")],
        None,
    )
    .await?;
    assert_eq!(st_ans, StatusCode::OK);
    assert_eq!(b_ans["data"].as_array().map(Vec::len), Some(1));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_min_submit_rebind_shortfall_and_atomic_finalize_publications(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state.clone());

    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        30,
        None,
        false,
    )
    .await?;

    let u1 = Uuid::new_v4();
    let s1 = Uuid::new_v4();
    mount_identity(&server, "u1", u1, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        u1,
        s1,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (_, started) = req_json(
        &app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule_id),
        Some("u1"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "d1"})),
    )
    .await?;
    let sid = Uuid::parse_str(started["data"]["sessionId"].as_str().ok_or("sid")?)?;

    let (st_min, b_min) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        Some("u1"),
        &[("x-device-id", "d1")],
        Some(json!({})),
    )
    .await?;
    assert_eq!(st_min, StatusCode::CONFLICT);
    assert_eq!(b_min["code"], "MIN_SUBMIT");

    sqlx::query("UPDATE exam_sessions SET started_at = $2 WHERE id = $1")
        .bind(sid)
        .bind(jiff_sqlx::Timestamp::from(
            now - SignedDuration::from_mins(35),
        ))
        .execute(&pool)
        .await?;

    req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/answers"),
        Some("u1"),
        &[("x-device-id", "d1")],
        Some(json!({"questionId": seeded.q1_id, "clientId": "dup-id", "answer": {"key": "B"}})),
    )
    .await?;

    let (st_rebind, b_rebind) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        Some("u1"),
        &[("x-device-id", "d1")],
        Some(json!({
            "pendingAnswers": [{"questionId": seeded.q2_id, "clientId": "dup-id", "answer": {"key": "B"}}]
        })),
    )
    .await?;
    assert_eq!(st_rebind, StatusCode::CONFLICT);
    assert_eq!(b_rebind["code"], "REBIND");

    let (st_short, b_short) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        Some("u1"),
        &[("x-device-id", "d1")],
        Some(json!({"expectedAnswerCount": 2})),
    )
    .await?;
    assert_eq!(st_short, StatusCode::CONFLICT);
    assert_eq!(b_short["code"], "SHORTFALL");

    let (f1, f2) = tokio::join!(
        finalize_session(&state, sid, FinalizeAs::Submitted, Timestamp::now()),
        finalize_session(&state, sid, FinalizeAs::Submitted, Timestamp::now()),
    );
    assert_eq!(f1?.status, ExamSessionStatus::Graded);
    assert_eq!(f2?.status, ExamSessionStatus::Graded);
    let pub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM score_publications WHERE session_id = $1")
            .bind(sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(pub_count, 1);

    let zero_exp_sid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at, deadline, finalize_at, status)
         VALUES ($1, $2, $3, $4, 'd2', '0123456789abcdef0123456789abcdef', $5, $6, $7, 'IN_PROGRESS')",
    )
    .bind(zero_exp_sid)
    .bind(seeded.schedule_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(90)))
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(20)))
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(10)))
    .execute(&pool)
    .await?;

    let expired_zero = finalize_due_sessions(&state, Timestamp::now()).await?;
    assert_eq!(expired_zero, 1);
    let zero_pub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM score_publications WHERE session_id = $1")
            .bind(zero_exp_sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(zero_pub_count, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn telemetry_events_heartbeat_suspension_and_resume_body_device(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;

    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    mount_identity(&server, "stu", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        student_id,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (_, started) = req_json(
        &app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule_id),
        Some("stu"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-x"})),
    )
    .await?;
    let sid = Uuid::parse_str(started["data"]["sessionId"].as_str().ok_or("sid")?)?;

    let (st_no_dev, _) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/heartbeat"),
        Some("stu"),
        &[],
        None,
    )
    .await?;
    assert_eq!(st_no_dev, StatusCode::BAD_REQUEST);

    let (st_v1, b_v1) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/violations"),
        Some("stu"),
        &[("x-device-id", "tab-x")],
        Some(json!({"count": 2})),
    )
    .await?;
    assert_eq!(st_v1, StatusCode::OK);
    assert_eq!(b_v1["data"]["violationCount"], 2);

    let (st_v2, b_v2) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/violations"),
        Some("stu"),
        &[("x-device-id", "tab-x")],
        Some(json!({"count": 1})),
    )
    .await?;
    assert_eq!(st_v2, StatusCode::OK);
    assert_eq!(b_v2["data"]["violationCount"], 2);

    let call_cid = Uuid::new_v4();
    let (st_s1, b_s1) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/suspension"),
        Some("stu"),
        &[("x-device-id", "tab-x")],
        Some(json!({"reason": "CALL", "seconds": 90, "clientId": call_cid})),
    )
    .await?;
    assert_eq!(st_s1, StatusCode::CREATED);
    assert_eq!(b_s1["data"]["extraMinutes"], 2);

    let (st_s2, b_s2) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/suspension"),
        Some("stu"),
        &[("x-device-id", "tab-x")],
        Some(json!({"reason": "CALL", "seconds": 90, "clientId": call_cid})),
    )
    .await?;
    assert_eq!(st_s2, StatusCode::CREATED);
    assert_eq!(b_s2["data"]["extraMinutes"], 0);
    assert_eq!(b_s2["data"]["deadline"], b_s1["data"]["deadline"]);

    let (st_ev, b_ev) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/events"),
        Some("stu"),
        &[("x-device-id", "tab-x")],
        Some(json!({
            "events": [{
                "clientId": "ev-left-1",
                "type": "LEFT_APP",
                "isViolation": false,
                "detail": "keluar sebentar",
                "occurredAt": Timestamp::now().to_string()
            }]
        })),
    )
    .await?;
    assert_eq!(st_ev, StatusCode::OK);
    assert_eq!(b_ev["data"]["requiresTokenReentry"], true);

    let (st_hb, b_hb) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/heartbeat"),
        Some("stu"),
        &[("x-device-id", "tab-x")],
        None,
    )
    .await?;
    assert_eq!(st_hb, StatusCode::OK);
    assert_eq!(b_hb["data"]["requiresTokenReentry"], true);

    let (st_res_rebind, b_res_rebind) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/resume"),
        Some("stu"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "other-dev"})),
    )
    .await?;
    assert_eq!(st_res_rebind, StatusCode::CONFLICT);
    assert_eq!(b_res_rebind["code"], "REBIND");

    let (st_res_ok, b_res_ok) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/resume"),
        Some("stu"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-x"})),
    )
    .await?;
    assert_eq!(st_res_ok, StatusCode::OK);
    assert_eq!(b_res_ok["data"]["requiresTokenReentry"], false);

    sqlx::query("UPDATE exam_sessions SET absent_since = $2 WHERE id = $1")
        .bind(sid)
        .bind(jiff_sqlx::Timestamp::from(
            Timestamp::now() - SignedDuration::from_mins(6),
        ))
        .execute(&pool)
        .await?;
    let (st_abs, b_abs) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/resume"),
        Some("stu"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-x"})),
    )
    .await?;
    assert_eq!(st_abs, StatusCode::FORBIDDEN);
    assert_eq!(b_abs["code"], "SESSION_LOCKED_BY_ABSENCE");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_recovery_audit_timeline_and_mirrors(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    mount_audit_sink(&server).await;
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;

    let stu_user = Uuid::new_v4();
    let stu_id = Uuid::new_v4();
    let admin_user = Uuid::new_v4();
    mount_identity(&server, "stu", stu_user, &["exam-sessions.take"]).await;
    mount_identity(
        &server,
        "admin",
        admin_user,
        &[
            "exam-sessions.read",
            "exam-sessions.release",
            "exam-rooms.manage-all",
            "exam-schedules.manage-all",
        ],
    )
    .await;
    mount_student_mocks(
        &server,
        stu_user,
        stu_id,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": stu_id, "userId": stu_user, "nis": "241001"}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"userId": stu_user, "name": "Ahmad Fauzan"}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"studentId": stu_id, "number": "241-001"}]
        })))
        .mount(&server)
        .await;

    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (_, started) = req_json(
        &app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule_id),
        Some("stu"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "dev-1"})),
    )
    .await?;
    let sid = Uuid::parse_str(started["data"]["sessionId"].as_str().ok_or("sid")?)?;

    let (st_list, b_list) = req_json(
        &app,
        Method::GET,
        &format!(
            "/exam-schedules/{}/sessions?page=1&limit=10",
            seeded.schedule_id
        ),
        Some("admin"),
        &[],
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(b_list["meta"]["total"], 1);
    assert_eq!(b_list["data"][0]["studentName"], "Ahmad Fauzan");
    assert_eq!(b_list["data"][0]["deviceBound"], true);

    let (st_rel, b_rel) = req_json(
        &app,
        Method::POST,
        &format!("/exam-sessions/{sid}/release"),
        Some("admin"),
        &[],
        Some(json!({"reason": "Tablet mati total"})),
    )
    .await?;
    assert_eq!(st_rel, StatusCode::CREATED);
    assert_eq!(b_rel["data"]["deviceBound"], false);

    let (st_ext, b_ext) = req_json(
        &app,
        Method::POST,
        &format!("/exam-sessions/{sid}/extend-time"),
        Some("admin"),
        &[],
        Some(json!({"minutes": 15, "reason": "Jaringan putus 15 menit"})),
    )
    .await?;
    assert_eq!(st_ext, StatusCode::OK);
    assert_eq!(b_ext["data"]["extraMinutes"], 15);

    sqlx::query(
        "UPDATE exam_sessions SET locked_by_violation = TRUE, violation_count = 3 WHERE id = $1",
    )
    .bind(sid)
    .execute(&pool)
    .await?;
    let (st_reopen, b_reopen) = req_json(
        &app,
        Method::POST,
        &format!("/exam-sessions/{sid}/reopen"),
        Some("admin"),
        &[],
        Some(json!({"reason": "Terkunci tidak sengaja"})),
    )
    .await?;
    assert_eq!(st_reopen, StatusCode::CREATED);
    assert_eq!(b_reopen["data"]["lockedByViolation"], false);
    assert_eq!(b_reopen["data"]["violationCount"], 0);

    let (st_reset, b_reset) = req_json(
        &app,
        Method::POST,
        &format!("/exam-sessions/{sid}/reset"),
        Some("admin"),
        &[],
        Some(json!({"reason": "Ulangi sesi dari awal"})),
    )
    .await?;
    assert_eq!(st_reset, StatusCode::CREATED);
    assert_eq!(b_reset["data"]["extraMinutes"], 0);

    let (st_aud, b_aud) = req_json(
        &app,
        Method::GET,
        &format!("/exam-sessions/{sid}/audit-logs"),
        Some("admin"),
        &[],
        None,
    )
    .await?;
    assert_eq!(st_aud, StatusCode::OK);
    assert_eq!(b_aud["data"].as_array().map(Vec::len), Some(4));

    let (st_tl, b_tl) = req_json(
        &app,
        Method::GET,
        &format!("/exam-sessions/{sid}/timeline"),
        Some("admin"),
        &[],
        None,
    )
    .await?;
    assert_eq!(st_tl, StatusCode::OK);
    assert_eq!(b_tl["data"].as_array().map(Vec::len), Some(4));

    let audit_hits = server
        .received_requests()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.url.path() == "/audit-logs")
        .count();
    assert_eq!(audit_hits, 4);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn task_5_handoff_exam_activities_closes_live_sessions(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state.clone());

    mount_audit_sink(&server).await;
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(30),
        now + SignedDuration::from_mins(60),
        60,
        0,
        None,
        true,
    )
    .await?;
    let activity_id = seeded.activity_id.ok_or("activity")?;
    let admin_id = Uuid::new_v4();
    mount_identity(
        &server,
        "admin-act",
        admin_id,
        &["exam-schedules.manage-all", "exam-schedules.manage"],
    )
    .await;

    let sid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at, deadline, finalize_at, status)
         VALUES ($1, $2, $3, $4, 'dev-1', '0123456789abcdef0123456789abcdef', $5, $6, $7, 'IN_PROGRESS')",
    )
    .bind(sid)
    .bind(seeded.schedule_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(20)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(40)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(50)))
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_answers (session_id, question_id, answer, client_id)
         VALUES ($1, $2, $3, 'c-hand')",
    )
    .bind(sid)
    .bind(seeded.q1_id)
    .bind(json!({"key": "B"}))
    .execute(&pool)
    .await?;

    let (st_patch, _) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-activities/{activity_id}"),
        Some("admin-act"),
        &[],
        Some(json!({"status": "CLOSED"})),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::OK);

    let row = sqlx::query("SELECT status, raw_score FROM exam_sessions WHERE id = $1")
        .bind(sid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(row.get::<String, _>("status"), "GRADED");
    assert_eq!(row.get::<Option<f64>, _>("raw_score"), Some(5.0));

    let audit_action: String =
        sqlx::query_scalar("SELECT action FROM exam_session_audit_logs WHERE session_id = $1")
            .bind(sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(audit_action, "CLOSED_BY_ADMIN");

    let seeded_auto = seed_exam(
        &pool,
        now - SignedDuration::from_mins(120),
        now - SignedDuration::from_mins(30),
        60,
        0,
        None,
        true,
    )
    .await?;
    let auto_act_id = seeded_auto.activity_id.ok_or("auto_act")?;
    let auto_sid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at, deadline, finalize_at, status)
         VALUES ($1, $2, $3, $4, 'dev-2', '0123456789abcdef0123456789abcdef', $5, $6, $7, 'IN_PROGRESS')",
    )
    .bind(auto_sid)
    .bind(seeded_auto.schedule_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(110)))
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(50)))
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(40)))
    .execute(&pool)
    .await?;

    let waiting = advance_activity_statuses(&state, now).await?;
    assert_eq!(waiting.closed, Vec::<Uuid>::new());

    let makeup_sched_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at,
          duration_minutes, type, kind, makeup_of_id, activity_id, min_submit_minutes, status, created_by_id)
         VALUES ($1, $2, 'ONLINE', $3, $4, $5, $6, 60, 'DAILY', 'MAKEUP', $7, $8, 0, 'SCHEDULED', $9)",
    )
    .bind(makeup_sched_id)
    .bind(seeded_auto.package)
    .bind(seeded_auto.classroom_id)
    .bind(seeded_auto.semester_id)
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(30)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(30)))
    .bind(seeded_auto.schedule_id)
    .bind(auto_act_id)
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let makeup_sid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at, deadline, finalize_at, status)
         VALUES ($1, $2, $3, $4, 'dev-3', '0123456789abcdef0123456789abcdef', $5, $6, $7, 'IN_PROGRESS')",
    )
    .bind(makeup_sid)
    .bind(makeup_sched_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(10)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(50)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(60)))
    .execute(&pool)
    .await?;

    let closed_sys = close_activity_sessions(&state, auto_act_id, SYSTEM_ACTOR_ID, now).await?;
    assert_eq!(closed_sys, 1);

    let auto_status: String = sqlx::query_scalar("SELECT status FROM exam_sessions WHERE id = $1")
        .bind(auto_sid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(auto_status, "GRADED");
    let pub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM score_publications WHERE session_id = $1")
            .bind(auto_sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(pub_count, 0);

    let auto_audit: (Uuid, String) = sqlx::query_as(
        "SELECT actor_id, action FROM exam_session_audit_logs WHERE session_id = $1",
    )
    .bind(auto_sid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(auto_audit.0, SYSTEM_ACTOR_ID);
    assert_eq!(auto_audit.1, "CLOSED_BY_ADMIN");

    let reqs = server.received_requests().await.unwrap_or_default();
    let system_mirror = reqs.iter().any(|r| {
        r.url.path() == "/audit-logs"
            && serde_json::from_slice::<Value>(&r.body).is_ok_and(|v| {
                v["action"] == "exam.session.closed_by_admin"
                    && v["resourceId"] == auto_sid.to_string()
                    && v["userId"].is_null()
            })
    });
    assert!(system_mirror);

    let advanced = advance_activity_statuses(&state, now).await?;
    assert!(advanced.closed.contains(&auto_act_id));

    let makeup_status: String =
        sqlx::query_scalar("SELECT status FROM exam_sessions WHERE id = $1")
            .bind(makeup_sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(makeup_status, "IN_PROGRESS");

    let direct_again = close_activity_sessions(&state, auto_act_id, SYSTEM_ACTOR_ID, now).await?;
    assert_eq!(direct_again, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn start_guards_web_not_allowed_late_entry_and_seat_override(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    let now = Timestamp::now();
    let strict_policy = json!({
        "allowWeb": false,
        "lateToleranceMinutes": 5,
        "gapRecordedMs": 30_000,
        "gapTokenMs": 120_000,
        "gapViolationMs": 300_000,
        "gapGraceCount": 0,
        "violationLimit": 3,
        "minSubmitMinutes": 0,
        "tokenRotationMinutes": 5
    });
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(20),
        now + SignedDuration::from_mins(60),
        60,
        0,
        Some(strict_policy),
        true,
    )
    .await?;
    let act_id = seeded.activity_id.ok_or("act")?;
    let event_id = Uuid::new_v4();
    let room_id = Uuid::new_v4();
    let author_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_events (id, semester_id, type, name, starts_at, ends_at, created_by_id)
         VALUES ($1, $2, 'MIDTERM', 'UTS', $3, $4, $5)",
    )
    .bind(event_id)
    .bind(seeded.semester_id)
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(24),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(120),
    ))
    .bind(author_id)
    .execute(&pool)
    .await?;
    sqlx::query("UPDATE exam_activities SET event_id = $2 WHERE id = $1")
        .bind(act_id)
        .bind(event_id)
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE exam_schedules SET event_id = $2 WHERE id = $1")
        .bind(seeded.schedule_id)
        .bind(event_id)
        .execute(&pool)
        .await?;
    sqlx::query(
        "INSERT INTO exam_rooms (id, event_id, code, name, capacity)
         VALUES ($1, $2, 'R-01', 'Ruang 01', 30)",
    )
    .bind(room_id)
    .bind(event_id)
    .execute(&pool)
    .await?;

    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    mount_identity(&server, "stu-guard", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        student_id,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let seat_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_room_seats (id, room_id, event_id, student_id, classroom_id, seat_number, allow_late_entry)
         VALUES ($1, $2, $3, $4, $5, 1, FALSE)",
    )
    .bind(seat_id)
    .bind(room_id)
    .bind(event_id)
    .bind(student_id)
    .bind(seeded.classroom_id)
    .execute(&pool)
    .await?;

    let room_code =
        derive_access_code(SECRET, &format!("room:{room_id}"), 0, Timestamp::now()).code;
    let start_uri = format!("/me/exams/{}/sessions", seeded.schedule_id);
    let page_url = format!("{ALLOWED_ORIGIN}/my-exams/{}/token", seeded.schedule_id);
    let (st_web, b_web) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("stu-guard"),
        &[
            ("x-client-platform", "web"),
            ("origin", ALLOWED_ORIGIN),
            ("x-page-url", &page_url),
            (
                "x-safeexambrowser-requesthash",
                &seb_hash(&page_url, "dev-key"),
            ),
        ],
        Some(json!({"accessCode": room_code, "deviceId": "pc-1"})),
    )
    .await?;
    assert_eq!(st_web, StatusCode::FORBIDDEN);
    assert_eq!(b_web["code"], "WEB_NOT_ALLOWED");

    let (st_late, b_late) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("stu-guard"),
        &[],
        Some(json!({"accessCode": room_code, "deviceId": "tab-late"})),
    )
    .await?;
    assert_eq!(st_late, StatusCode::FORBIDDEN);
    assert_eq!(b_late["code"], "LATE_ENTRY_FORBIDDEN");

    sqlx::query("UPDATE exam_room_seats SET allow_late_entry = TRUE WHERE id = $1")
        .bind(seat_id)
        .execute(&pool)
        .await?;

    let (st_ok, b_ok) = req_json(
        &app,
        Method::POST,
        &start_uri,
        Some("stu-guard"),
        &[],
        Some(json!({"accessCode": room_code, "deviceId": "tab-late"})),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert!(b_ok["data"]["sessionId"].is_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn violation_lock_absence_gap_heartbeat_and_suspension_validation(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    let now = Timestamp::now();
    let policy = json!({
        "allowWeb": true,
        "lateToleranceMinutes": 30,
        "gapRecordedMs": 30_000,
        "gapTokenMs": 120_000,
        "gapViolationMs": 300_000,
        "gapGraceCount": 0,
        "violationLimit": 2,
        "minSubmitMinutes": 0,
        "tokenRotationMinutes": 5
    });
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        Some(policy),
        true,
    )
    .await?;

    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    mount_identity(&server, "stu-vio", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        student_id,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let code = access_code_for_schedule(seeded.schedule_id, seeded.activity_id, Timestamp::now());
    let (_, started) = req_json(
        &app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule_id),
        Some("stu-vio"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-v"})),
    )
    .await?;
    let sid = Uuid::parse_str(started["data"]["sessionId"].as_str().ok_or("sid")?)?;

    let (st_bad_uuid, _) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/suspension"),
        Some("stu-vio"),
        &[("x-device-id", "tab-v")],
        Some(json!({"reason": "CALL", "seconds": 60, "clientId": Uuid::nil()})),
    )
    .await?;
    assert_eq!(st_bad_uuid, StatusCode::BAD_REQUEST);

    sqlx::query("UPDATE exam_sessions SET last_seen_at = $2 WHERE id = $1")
        .bind(sid)
        .bind(jiff_sqlx::Timestamp::from(
            Timestamp::now() - SignedDuration::from_secs(150),
        ))
        .execute(&pool)
        .await?;
    let (st_hb, b_hb) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/heartbeat"),
        Some("stu-vio"),
        &[("x-device-id", "tab-v")],
        None,
    )
    .await?;
    assert_eq!(st_hb, StatusCode::OK);
    assert_eq!(b_hb["data"]["requiresTokenReentry"], true);

    let gap_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_session_events WHERE session_id = $1 AND type = 'ABSENCE_GAP'",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(gap_count, 1);

    let (st_ev, b_ev) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/events"),
        Some("stu-vio"),
        &[("x-device-id", "tab-v")],
        Some(json!({
            "events": [
                {"clientId": "v-1", "type": "SCREEN_OFF", "isViolation": true, "occurredAt": Timestamp::now().to_string()},
                {"clientId": "v-2", "type": "OVERLAY_OR_SHADE", "isViolation": true, "occurredAt": Timestamp::now().to_string()}
            ]
        })),
    )
    .await?;
    assert_eq!(st_ev, StatusCode::OK);
    assert_eq!(b_ev["data"]["lockedByViolation"], true);

    let (st_ans_lock, b_ans_lock) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/answers"),
        Some("stu-vio"),
        &[("x-device-id", "tab-v")],
        Some(json!({"questionId": seeded.q1_id, "clientId": "lk-1", "answer": {"key": "A"}})),
    )
    .await?;
    assert_eq!(st_ans_lock, StatusCode::FORBIDDEN);
    assert_eq!(b_ans_lock["code"], "SESSION_LOCKED_BY_VIOLATION");

    let (st_res_lock, b_res_lock) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/resume"),
        Some("stu-vio"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-v"})),
    )
    .await?;
    assert_eq!(st_res_lock, StatusCode::FORBIDDEN);
    assert_eq!(b_res_lock["code"], "SESSION_LOCKED_BY_VIOLATION");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn single_answer_replay_conflict_empty_submit_and_schedule_scope(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;

    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    mount_identity(&server, "stu-one", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        student_id,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (_, started) = req_json(
        &app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule_id),
        Some("stu-one"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-1"})),
    )
    .await?;
    let sid = Uuid::parse_str(started["data"]["sessionId"].as_str().ok_or("sid")?)?;

    let (st_a1, b_a1) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/answers"),
        Some("stu-one"),
        &[("x-device-id", "tab-1")],
        Some(json!({"questionId": seeded.q1_id, "clientId": "single-c1", "answer": {"key": "B"}})),
    )
    .await?;
    assert_eq!(st_a1, StatusCode::CREATED);

    let (st_rep, b_rep) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/answers"),
        Some("stu-one"),
        &[("x-device-id", "tab-1")],
        Some(json!({"questionId": seeded.q1_id, "clientId": "single-c1", "answer": {"key": "A"}})),
    )
    .await?;
    assert_eq!(st_rep, StatusCode::CREATED);
    assert_eq!(b_rep["data"]["updatedAt"], b_a1["data"]["updatedAt"]);

    let (st_conf, _) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/answers"),
        Some("stu-one"),
        &[("x-device-id", "tab-1")],
        Some(json!({"questionId": seeded.q2_id, "clientId": "single-c1", "answer": {"key": "A"}})),
    )
    .await?;
    assert_eq!(st_conf, StatusCode::CONFLICT);

    let (st_empty, b_empty) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        Some("stu-one"),
        &[("x-device-id", "tab-1")],
        None,
    )
    .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(b_empty["data"]["answersStored"], true);
    assert_eq!(b_empty["data"]["confirmedAnswerCount"], 1);

    let (st_again, b_again) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        Some("stu-one"),
        &[("x-device-id", "tab-1")],
        Some(json!({
            "pendingAnswers": [{"questionId": seeded.q1_id, "clientId": "single-c1", "answer": {"key": "B"}}]
        })),
    )
    .await?;
    assert_eq!(st_again, StatusCode::OK);
    assert_eq!(b_again["data"]["answersStored"], true);

    let (st_miss, b_miss) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        Some("stu-one"),
        &[("x-device-id", "tab-1")],
        Some(json!({
            "pendingAnswers": [{"questionId": seeded.q2_id, "clientId": "never-sent", "answer": {"key": "A"}}]
        })),
    )
    .await?;
    assert_eq!(st_miss, StatusCode::OK);
    assert_eq!(b_miss["data"]["answersStored"], false);

    let other_teacher = Uuid::new_v4();
    let other_emp = Uuid::new_v4();
    mount_identity(&server, "t-other", other_teacher, &["exam-sessions.read"]).await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{other_teacher}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {"id": other_emp}})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments"))
        .and(query_param("teacherId", other_emp.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .mount(&server)
        .await;

    let (st_forbid, _) = req_json(
        &app,
        Method::GET,
        &format!("/exam-schedules/{}/sessions", seeded.schedule_id),
        Some("t-other"),
        &[],
        None,
    )
    .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn absence_locked_session_recovers_via_reopen_and_reset_then_resumes(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    mount_audit_sink(&server).await;
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;

    let stu_user = Uuid::new_v4();
    let stu_id = Uuid::new_v4();
    let admin_id = Uuid::new_v4();
    mount_identity(&server, "stu-abs", stu_user, &["exam-sessions.take"]).await;
    mount_identity(
        &server,
        "admin-abs",
        admin_id,
        &[
            "exam-sessions.read",
            "exam-sessions.release",
            "exam-rooms.manage-all",
            "exam-schedules.manage-all",
        ],
    )
    .await;
    mount_student_mocks(
        &server,
        stu_user,
        stu_id,
        Uuid::new_v4(),
        seeded.classroom_id,
        seeded.semester_id,
        seeded.subject_id,
    )
    .await;

    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
    let (_, started) = req_json(
        &app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule_id),
        Some("stu-abs"),
        &[],
        Some(json!({"accessCode": code, "deviceId": "tab-abs"})),
    )
    .await?;
    let sid = Uuid::parse_str(started["data"]["sessionId"].as_str().ok_or("sid")?)?;

    for action in ["reopen", "reset"] {
        sqlx::query(
            "UPDATE exam_sessions
             SET locked_by_violation = TRUE, absent_since = $2, last_seen_at = $2
             WHERE id = $1",
        )
        .bind(sid)
        .bind(jiff_sqlx::Timestamp::from(
            Timestamp::now() - SignedDuration::from_mins(10),
        ))
        .execute(&pool)
        .await?;

        let (st_rec, _) = req_json(
            &app,
            Method::POST,
            &format!("/exam-sessions/{sid}/{action}"),
            Some("admin-abs"),
            &[],
            Some(json!({"reason": "Pulihkan sesi terkunci absen"})),
        )
        .await?;
        assert_eq!(st_rec, StatusCode::CREATED);

        let resume_code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());
        let (st_res, _) = req_json(
            &app,
            Method::POST,
            &format!("/student-exams/{sid}/resume"),
            Some("stu-abs"),
            &[],
            Some(json!({"accessCode": resume_code, "deviceId": "tab-abs"})),
        )
        .await?;
        assert_eq!(st_res, StatusCode::OK);

        let row = sqlx::query(
            "SELECT absent_since, locked_by_violation FROM exam_sessions WHERE id = $1",
        )
        .bind(sid)
        .fetch_one(&pool)
        .await?;
        assert!(
            row.get::<Option<jiff_sqlx::Timestamp>, _>("absent_since")
                .is_none()
        );
        assert!(!row.get::<bool, _>("locked_by_violation"));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resume_on_closed_sessions_with_stale_absence_returns_409_without_mutating(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let storage = Arc::new(MemoryStorage::default());
    let state = make_state(pool.clone(), &server.uri(), storage)?;
    let app = make_app(state);

    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        60,
        0,
        None,
        false,
    )
    .await?;

    let stu_user = Uuid::new_v4();
    mount_identity(&server, "stu-closed", stu_user, &["exam-sessions.take"]).await;
    let code = access_code_for_schedule(seeded.schedule_id, None, Timestamp::now());

    for closed_status in ["EXPIRED", "SUBMITTED", "GRADED"] {
        let sid = Uuid::new_v4();
        let stale_absent = Timestamp::now() - SignedDuration::from_mins(10);
        sqlx::query(
            "INSERT INTO exam_sessions
             (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at, deadline,
              finalize_at, status, submitted_at, absent_since, locked_by_violation)
             VALUES ($1, $2, $3, $4, 'tab-c', '0123456789abcdef0123456789abcdef', $5, $6, $7, $8, $9, $10, FALSE)",
        )
        .bind(sid)
        .bind(seeded.schedule_id)
        .bind(Uuid::new_v4())
        .bind(stu_user)
        .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_mins(20)))
        .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(40)))
        .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(50)))
        .bind(closed_status)
        .bind(((closed_status != "EXPIRED").then_some(now - SignedDuration::from_mins(5))).map(jiff_sqlx::Timestamp::from))
        .bind(jiff_sqlx::Timestamp::from(stale_absent))
        .execute(&pool)
        .await?;

        let (st_res, _) = req_json(
            &app,
            Method::POST,
            &format!("/student-exams/{sid}/resume"),
            Some("stu-closed"),
            &[],
            Some(json!({"accessCode": code, "deviceId": "tab-c"})),
        )
        .await?;
        assert_eq!(st_res, StatusCode::CONFLICT);

        let locked: bool =
            sqlx::query_scalar("SELECT locked_by_violation FROM exam_sessions WHERE id = $1")
                .bind(sid)
                .fetch_one(&pool)
                .await?;
        assert!(!locked);
    }
    Ok(())
}
