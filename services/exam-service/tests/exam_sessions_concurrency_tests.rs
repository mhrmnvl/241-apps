use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_sessions::{bulk_router, router};
use exam_service::shared::access_code::derive_access_code;
use exam_service::shared::policy::{ExamType, default_policy};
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
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use tokio::sync::{Barrier, Mutex, Semaphore};
use tokio::task::JoinSet;
use tower::ServiceExt;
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
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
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
        storage: Arc::new(MemoryStorage::default()),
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
    router().merge(bulk_router()).with_state(state)
}

async fn req_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    for (k, v) in headers {
        builder = builder.header(*k, *v);
    }
    let req = match body {
        Some(v) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&v)?))?,
        None => builder.body(Body::empty())?,
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes)?;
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
                "username": "user@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_student_mocks(
    server: &MockServer,
    user_id: Uuid,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    subject_id: Uuid,
) {
    let enrollment_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path(format!("/students/by-user/{user_id}")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": {"studentId": student_id}})),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/student-enrollments/active/by-student/{student_id}"
        )))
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
        .and(path("/students/participant-numbers"))
        .and(query_param("studentId", student_id.to_string()))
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
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"data": {"ok": true}})))
        .mount(server)
        .await;
}

struct Seeded {
    semester: Uuid,
    subject: Uuid,
    classroom: Uuid,
    activity: Uuid,
    schedule: Uuid,
    q1: Uuid,
    q2: Uuid,
}

async fn insert_mc_question(
    pool: &PgPool,
    package_id: Uuid,
    subject_id: Uuid,
    grade_id: Uuid,
    author_id: Uuid,
    idx: i32,
    qid: Uuid,
) -> TestResult {
    let mc = json!({
        "choices": [{"key": "A", "html": "<p>A</p>"}, {"key": "B", "html": "<p>B</p>"}],
        "answer": {"key": "B"}
    });
    sqlx::query(
        "INSERT INTO questions (id, package_id, subject_id, grade_id, author_employee_id, type, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'MULTIPLE_CHOICE', $6)",
    )
    .bind(qid)
    .bind(package_id)
    .bind(subject_id)
    .bind(grade_id)
    .bind(Uuid::new_v4())
    .bind(author_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO question_versions (question_id, number, body_html, content, points, created_by_id)
         VALUES ($1, 1, '<p>Soal</p>', $2, 5.0, $3)",
    )
    .bind(qid)
    .bind(&mc)
    .bind(author_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_package_items (package_id, question_id, question_version, position)
         VALUES ($1, $2, 1, $3)",
    )
    .bind(package_id)
    .bind(qid)
    .bind(idx)
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_activity_and_schedule(
    pool: &PgPool,
    s: &Seeded,
    package: Uuid,
    grade: Uuid,
    author: Uuid,
    window: (Timestamp, Timestamp),
    policy: Option<Value>,
) -> TestResult {
    let policy_json = policy.unwrap_or_else(|| {
        serde_json::to_value(default_policy(ExamType::Daily)).unwrap_or(json!({}))
    });
    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, grade_id, subject_id, package_id, type, token_mode, policy,
          starts_at, ends_at, duration_minutes, delivery_mode, status, auto_status, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'DAILY', 'ROTATING', $6, $7, $8, 60, 'ONLINE', 'ACTIVE', TRUE, $9)",
    )
    .bind(s.activity)
    .bind(s.semester)
    .bind(grade)
    .bind(s.subject)
    .bind(package)
    .bind(policy_json)
    .bind(jiff_sqlx::Timestamp::from(window.0))
    .bind(jiff_sqlx::Timestamp::from(window.1))
    .bind(author)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at,
          duration_minutes, type, kind, activity_id, min_submit_minutes, status, created_by_id)
         VALUES ($1, $2, 'ONLINE', $3, $4, $5, $6, 60, 'DAILY', 'REGULAR', $7, 0, 'SCHEDULED', $8)",
    )
    .bind(s.schedule)
    .bind(package)
    .bind(s.classroom)
    .bind(s.semester)
    .bind(jiff_sqlx::Timestamp::from(window.0))
    .bind(jiff_sqlx::Timestamp::from(window.1))
    .bind(s.activity)
    .bind(author)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_exam(
    pool: &PgPool,
    starts_at: Timestamp,
    ends_at: Timestamp,
    policy: Option<Value>,
) -> Result<Seeded, Box<dyn std::error::Error>> {
    let author = Uuid::new_v4();
    let grade = Uuid::new_v4();
    let package = Uuid::new_v4();
    let seeded = Seeded {
        semester: Uuid::new_v4(),
        subject: Uuid::new_v4(),
        classroom: Uuid::new_v4(),
        activity: Uuid::new_v4(),
        schedule: Uuid::new_v4(),
        q1: Uuid::new_v4(),
        q2: Uuid::new_v4(),
    };
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, 'Paket', $2, $3, 'LOCKED', $4)",
    )
    .bind(package)
    .bind(seeded.subject)
    .bind(grade)
    .bind(author)
    .execute(pool)
    .await?;
    insert_mc_question(pool, package, seeded.subject, grade, author, 1, seeded.q1).await?;
    insert_mc_question(pool, package, seeded.subject, grade, author, 2, seeded.q2).await?;
    insert_activity_and_schedule(
        pool,
        &seeded,
        package,
        grade,
        author,
        (starts_at, ends_at),
        policy,
    )
    .await?;
    Ok(seeded)
}

fn code_for(activity_id: Uuid, now: Timestamp) -> String {
    derive_access_code(SECRET, &format!("activity:{activity_id}"), 0, now).code
}

fn seb_hash(url: &str, key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    hasher.update(key.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

async fn start_native_session(
    app: &Router,
    seeded: &Seeded,
    token: &str,
    device_id: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let code = code_for(seeded.activity, Timestamp::now());
    let (st, body) = req_json(
        app,
        Method::POST,
        &format!("/me/exams/{}/sessions", seeded.schedule),
        token,
        &[],
        Some(json!({"accessCode": code, "deviceId": device_id})),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    Ok(Uuid::parse_str(
        body["data"]["sessionId"].as_str().ok_or("sid")?,
    )?)
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_events_retry_and_heartbeat_race_never_double_count_or_unlock(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = make_app(make_state(pool.clone(), &server.uri())?);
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
        Some(policy),
    )
    .await?;

    let user1 = Uuid::new_v4();
    mount_identity(&server, "s1", user1, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user1,
        Uuid::new_v4(),
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;
    let sid1 = start_native_session(&app, &seeded, "s1", "tab-1").await?;

    let barrier = Arc::new(Barrier::new(6));
    let mut set = JoinSet::new();
    for _ in 0..6 {
        let app_c = app.clone();
        let b = Arc::clone(&barrier);
        let uri = format!("/student-exams/{sid1}/events");
        set.spawn(async move {
            b.wait().await;
            req_json(
                &app_c,
                Method::POST,
                &uri,
                "s1",
                &[("x-device-id", "tab-1")],
                Some(json!({
                    "events": [{
                        "clientId": "dup-v1",
                        "type": "SCREEN_OFF",
                        "isViolation": true,
                        "occurredAt": Timestamp::now().to_string()
                    }]
                })),
            )
            .await
            .map(|(st, _)| st)
            .map_err(|e| e.to_string())
        });
    }
    while let Some(res) = set.join_next().await {
        assert_eq!(res??, StatusCode::OK);
    }
    let vcount1: i32 =
        sqlx::query_scalar("SELECT violation_count FROM exam_sessions WHERE id = $1")
            .bind(sid1)
            .fetch_one(&pool)
            .await?;
    assert_eq!(vcount1, 1);

    sqlx::query("UPDATE exam_sessions SET last_seen_at = $2 WHERE id = $1")
        .bind(sid1)
        .bind(jiff_sqlx::Timestamp::from(
            Timestamp::now() - SignedDuration::from_secs(150),
        ))
        .execute(&pool)
        .await?;
    let race_b = Arc::new(Barrier::new(2));
    let app_ev = app.clone();
    let app_hb = app.clone();
    let b_ev = Arc::clone(&race_b);
    let b_hb = Arc::clone(&race_b);
    let ev_uri = format!("/student-exams/{sid1}/events");
    let hb_uri = format!("/student-exams/{sid1}/heartbeat");
    let ev_fut = tokio::spawn(async move {
        b_ev.wait().await;
        req_json(
            &app_ev,
            Method::POST,
            &ev_uri,
            "s1",
            &[("x-device-id", "tab-1")],
            Some(json!({
                "events": [{
                    "clientId": "lock-v2",
                    "type": "OVERLAY_OR_SHADE",
                    "isViolation": true,
                    "occurredAt": Timestamp::now().to_string()
                }]
            })),
        )
        .await
        .map(|(st, _)| st)
        .map_err(|e| e.to_string())
    });
    let hb_fut = tokio::spawn(async move {
        b_hb.wait().await;
        req_json(
            &app_hb,
            Method::POST,
            &hb_uri,
            "s1",
            &[("x-device-id", "tab-1")],
            None,
        )
        .await
        .map(|(st, _)| st)
        .map_err(|e| e.to_string())
    });
    assert_eq!(ev_fut.await??, StatusCode::OK);
    assert_eq!(hb_fut.await??, StatusCode::OK);
    let row1 =
        sqlx::query("SELECT violation_count, locked_by_violation FROM exam_sessions WHERE id = $1")
            .bind(sid1)
            .fetch_one(&pool)
            .await?;
    assert!(row1.get::<bool, _>("locked_by_violation"));
    assert!(row1.get::<i32, _>("violation_count") >= 2);

    let user2 = Uuid::new_v4();
    mount_identity(&server, "s2", user2, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user2,
        Uuid::new_v4(),
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;
    let sid2 = start_native_session(&app, &seeded, "s2", "tab-2").await?;
    sqlx::query("UPDATE exam_sessions SET last_seen_at = $2 WHERE id = $1")
        .bind(sid2)
        .bind(jiff_sqlx::Timestamp::from(
            Timestamp::now() - SignedDuration::from_secs(150),
        ))
        .execute(&pool)
        .await?;

    let hb_bar = Arc::new(Barrier::new(6));
    let mut hb_set = JoinSet::new();
    for _ in 0..6 {
        let app_c = app.clone();
        let b = Arc::clone(&hb_bar);
        let uri = format!("/student-exams/{sid2}/heartbeat");
        hb_set.spawn(async move {
            b.wait().await;
            req_json(
                &app_c,
                Method::POST,
                &uri,
                "s2",
                &[("x-device-id", "tab-2")],
                None,
            )
            .await
            .map(|(st, _)| st)
            .map_err(|e| e.to_string())
        });
    }
    while let Some(res) = hb_set.join_next().await {
        assert_eq!(res??, StatusCode::OK);
    }
    let gap_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_session_events WHERE session_id = $1 AND type = 'ABSENCE_GAP'",
    )
    .bind(sid2)
    .fetch_one(&pool)
    .await?;
    assert_eq!(gap_rows, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_suspension_same_and_distinct_client_ids(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(120),
        None,
    )
    .await?;

    let user_id = Uuid::new_v4();
    mount_identity(&server, "sus", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        Uuid::new_v4(),
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;
    let sid = start_native_session(&app, &seeded, "sus", "tab-sus").await?;
    let initial_deadline: Timestamp = sqlx::query_scalar::<_, jiff_sqlx::Timestamp>(
        "SELECT deadline FROM exam_sessions WHERE id = $1",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await?
    .to_jiff();

    let shared_cid = Uuid::new_v4();
    let b1 = Arc::new(Barrier::new(6));
    let mut set1 = JoinSet::new();
    for _ in 0..6 {
        let app_c = app.clone();
        let b = Arc::clone(&b1);
        let uri = format!("/student-exams/{sid}/suspension");
        set1.spawn(async move {
            b.wait().await;
            req_json(
                &app_c,
                Method::POST,
                &uri,
                "sus",
                &[("x-device-id", "tab-sus")],
                Some(json!({"reason": "CALL", "seconds": 90, "clientId": shared_cid})),
            )
            .await
            .map(|(st, body)| (st, body["data"]["extraMinutes"].as_i64().unwrap_or(-1)))
            .map_err(|e| e.to_string())
        });
    }
    let mut added_counts = Vec::new();
    while let Some(res) = set1.join_next().await {
        let (st, mins) = res??;
        assert_eq!(st, StatusCode::CREATED);
        added_counts.push(mins);
    }
    assert_eq!(added_counts.iter().filter(|&&m| m == 2).count(), 1);
    assert_eq!(added_counts.iter().filter(|&&m| m == 0).count(), 5);
    let extra_after_same: i32 =
        sqlx::query_scalar("SELECT extra_minutes FROM exam_sessions WHERE id = $1")
            .bind(sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(extra_after_same, 2);

    let b2 = Arc::new(Barrier::new(4));
    let mut set2 = JoinSet::new();
    for _ in 0..4 {
        let app_c = app.clone();
        let b = Arc::clone(&b2);
        let uri = format!("/student-exams/{sid}/suspension");
        let distinct_cid = Uuid::new_v4();
        set2.spawn(async move {
            b.wait().await;
            req_json(
                &app_c,
                Method::POST,
                &uri,
                "sus",
                &[("x-device-id", "tab-sus")],
                Some(json!({"reason": "CALL", "seconds": 60, "clientId": distinct_cid})),
            )
            .await
            .map(|(st, body)| (st, body["data"]["extraMinutes"].as_i64().unwrap_or(-1)))
            .map_err(|e| e.to_string())
        });
    }
    while let Some(res) = set2.join_next().await {
        let (st, mins) = res??;
        assert_eq!(st, StatusCode::CREATED);
        assert_eq!(mins, 1);
    }
    let row = sqlx::query("SELECT extra_minutes, deadline FROM exam_sessions WHERE id = $1")
        .bind(sid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(row.get::<i32, _>("extra_minutes"), 6);
    assert_eq!(
        row.get::<jiff_sqlx::Timestamp, _>("deadline").to_jiff(),
        initial_deadline + SignedDuration::from_mins(6)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rejected_start_never_mutates_session_client_on_device_mismatch_or_closed(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        None,
    )
    .await?;

    let user_id = Uuid::new_v4();
    mount_identity(&server, "cli", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        Uuid::new_v4(),
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;
    let sid = start_native_session(&app, &seeded, "cli", "tab-owner").await?;

    let seb_key = "a".repeat(64);
    sqlx::query(
        "INSERT INTO seb_configs (name, config_key, storage_key, is_active, created_by_id)
         VALUES ('Sekolah', $1, 'seb-configs/test.seb', TRUE, $2)",
    )
    .bind(&seb_key)
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;

    let code = code_for(seeded.activity, Timestamp::now());
    let start_uri = format!("/me/exams/{}/sessions", seeded.schedule);
    let page_url = format!("{ALLOWED_ORIGIN}/my-exams/{}/token", seeded.schedule);
    let seb_proof = json!({"pageUrl": page_url, "configKeyHash": seb_hash(&page_url, &seb_key)});

    let (st_mismatch, _) = req_json(
        &app,
        Method::POST,
        &start_uri,
        "cli",
        &[("x-client-platform", "web")],
        Some(json!({"accessCode": code, "deviceId": "pc-intruder", "seb": seb_proof})),
    )
    .await?;
    assert_eq!(st_mismatch, StatusCode::CONFLICT);

    let client_after_mismatch: String =
        sqlx::query_scalar("SELECT client FROM exam_sessions WHERE id = $1")
            .bind(sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(client_after_mismatch, "ISTIQRA");

    let (st_sub, _) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        "cli",
        &[("x-device-id", "tab-owner")],
        None,
    )
    .await?;
    assert_eq!(st_sub, StatusCode::OK);

    let (st_closed, _) = req_json(
        &app,
        Method::POST,
        &start_uri,
        "cli",
        &[("x-client-platform", "web")],
        Some(json!({"accessCode": code, "deviceId": "tab-owner", "seb": seb_proof})),
    )
    .await?;
    assert_eq!(st_closed, StatusCode::CONFLICT);

    let client_after_closed: String =
        sqlx::query_scalar("SELECT client FROM exam_sessions WHERE id = $1")
            .bind(sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(client_after_closed, "ISTIQRA");

    let user2 = Uuid::new_v4();
    mount_identity(&server, "cli2", user2, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user2,
        Uuid::new_v4(),
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;
    let sid2 = start_native_session(&app, &seeded, "cli2", "tab-old").await?;
    sqlx::query("UPDATE exam_sessions SET device_id = NULL WHERE id = $1")
        .bind(sid2)
        .execute(&pool)
        .await?;
    let (st_rebind, _) = req_json(
        &app,
        Method::POST,
        &start_uri,
        "cli2",
        &[("x-client-platform", "web")],
        Some(json!({"accessCode": code, "deviceId": "pc-new", "seb": seb_proof})),
    )
    .await?;
    assert_eq!(st_rebind, StatusCode::CREATED);
    let row2 = sqlx::query("SELECT device_id, client FROM exam_sessions WHERE id = $1")
        .bind(sid2)
        .fetch_one(&pool)
        .await?;
    assert_eq!(
        row2.get::<Option<String>, _>("device_id").as_deref(),
        Some("pc-new")
    );
    assert_eq!(row2.get::<String, _>("client"), "SEB");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_wrong_access_code_lockout_atomic_at_five_failures(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        None,
    )
    .await?;

    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    mount_identity(&server, "brute", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        student_id,
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;

    let bar = Arc::new(Barrier::new(8));
    let mut set = JoinSet::new();
    for i in 0..8 {
        let app_c = app.clone();
        let b = Arc::clone(&bar);
        let uri = format!("/me/exams/{}/sessions", seeded.schedule);
        set.spawn(async move {
            b.wait().await;
            req_json(
                &app_c,
                Method::POST,
                &uri,
                "brute",
                &[],
                Some(json!({"accessCode": "ZZZZZZ", "deviceId": format!("dev-{i}")})),
            )
            .await
            .map(|(st, _)| st)
            .map_err(|e| e.to_string())
        });
    }
    let mut forbidden = 0_usize;
    let mut locked = 0_usize;
    while let Some(res) = set.join_next().await {
        match res?? {
            StatusCode::FORBIDDEN => forbidden += 1,
            StatusCode::TOO_MANY_REQUESTS => locked += 1,
            other => return Err(format!("unexpected status {other}").into()),
        }
    }
    assert_eq!(forbidden, 5);
    assert_eq!(locked, 3);

    let row = sqlx::query(
        "SELECT failures, locked_until FROM exam_access_attempts WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(seeded.schedule)
    .bind(student_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(row.get::<i32, _>("failures"), 0);
    assert!(
        row.get::<Option<jiff_sqlx::Timestamp>, _>("locked_until")
            .is_some()
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_admin_reopen_and_extend_time_atomic_validation_and_audit(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(120),
        None,
    )
    .await?;

    let stu_user = Uuid::new_v4();
    let admin_id = Uuid::new_v4();
    mount_identity(&server, "stu-rec", stu_user, &["exam-sessions.take"]).await;
    mount_identity(&server, "adm-rec", admin_id, &["exam-rooms.manage-all"]).await;
    mount_student_mocks(
        &server,
        stu_user,
        Uuid::new_v4(),
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;
    let sid = start_native_session(&app, &seeded, "stu-rec", "tab-rec").await?;
    let (st_sub, _) = req_json(
        &app,
        Method::POST,
        &format!("/student-exams/{sid}/submit"),
        "stu-rec",
        &[("x-device-id", "tab-rec")],
        None,
    )
    .await?;
    assert_eq!(st_sub, StatusCode::OK);

    let b_reopen = Arc::new(Barrier::new(4));
    let mut reopen_set = JoinSet::new();
    for _ in 0..4 {
        let app_c = app.clone();
        let b = Arc::clone(&b_reopen);
        let uri = format!("/exam-sessions/{sid}/reopen");
        reopen_set.spawn(async move {
            b.wait().await;
            req_json(
                &app_c,
                Method::POST,
                &uri,
                "adm-rec",
                &[],
                Some(json!({"reason": "Tertekan kumpulkan tidak sengaja"})),
            )
            .await
            .map(|(st, _)| st)
            .map_err(|e| e.to_string())
        });
    }
    let mut created = 0_usize;
    let mut conflicts = 0_usize;
    while let Some(res) = reopen_set.join_next().await {
        match res?? {
            StatusCode::CREATED => created += 1,
            StatusCode::CONFLICT => conflicts += 1,
            other => return Err(format!("unexpected reopen status {other}").into()),
        }
    }
    assert_eq!(created, 1);
    assert_eq!(conflicts, 3);
    let reopen_audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_session_audit_logs WHERE session_id = $1 AND action = 'REOPEN_SESSION'",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(reopen_audits, 1);

    let b_ext = Arc::new(Barrier::new(2));
    let mut ext_set = JoinSet::new();
    for _ in 0..2 {
        let app_c = app.clone();
        let b = Arc::clone(&b_ext);
        let uri = format!("/exam-sessions/{sid}/extend-time");
        ext_set.spawn(async move {
            b.wait().await;
            req_json(
                &app_c,
                Method::POST,
                &uri,
                "adm-rec",
                &[],
                Some(json!({"minutes": 15, "reason": "Kompensasi jaringan ruang ujian"})),
            )
            .await
            .map(|(st, _)| st)
            .map_err(|e| e.to_string())
        });
    }
    while let Some(res) = ext_set.join_next().await {
        assert_eq!(res??, StatusCode::OK);
    }
    let final_extra: i32 =
        sqlx::query_scalar("SELECT extra_minutes FROM exam_sessions WHERE id = $1")
            .bind(sid)
            .fetch_one(&pool)
            .await?;
    assert_eq!(final_extra, 30);

    let ext_metas: Vec<Value> = sqlx::query_scalar(
        "SELECT metadata FROM exam_session_audit_logs
         WHERE session_id = $1 AND action = 'EXTEND_TIME'
         ORDER BY created_at ASC, id ASC",
    )
    .bind(sid)
    .fetch_all(&pool)
    .await?;
    let mut recorded: Vec<i64> = ext_metas
        .iter()
        .filter_map(|m| m["extraMinutes"].as_i64())
        .collect();
    recorded.sort_unstable();
    assert_eq!(recorded, vec![15, 30]);

    for (qid, cid) in [(seeded.q1, "r-c1"), (seeded.q2, "r-c2")] {
        sqlx::query(
            "INSERT INTO exam_answers (session_id, question_id, answer, client_id)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(sid)
        .bind(qid)
        .bind(json!({"key": "B"}))
        .bind(cid)
        .execute(&pool)
        .await?;
    }
    let (st_rst, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-sessions/{sid}/reset"),
        "adm-rec",
        &[],
        Some(json!({"reason": "Reset ulang sesi peserta"})),
    )
    .await?;
    assert_eq!(st_rst, StatusCode::CREATED);
    let reset_meta: Value = sqlx::query_scalar(
        "SELECT metadata FROM exam_session_audit_logs
         WHERE session_id = $1 AND action = 'RESET_SESSION'",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(reset_meta["from"], "IN_PROGRESS");
    assert_eq!(reset_meta["answerCount"], 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn resume_atomic_does_not_clobber_concurrent_lock_or_close(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let now = Timestamp::now();
    let seeded = seed_exam(
        &pool,
        now - SignedDuration::from_mins(10),
        now + SignedDuration::from_mins(90),
        None,
    )
    .await?;

    let user_id = Uuid::new_v4();
    mount_identity(&server, "res-lk", user_id, &["exam-sessions.take"]).await;
    mount_student_mocks(
        &server,
        user_id,
        Uuid::new_v4(),
        seeded.classroom,
        seeded.semester,
        seeded.subject,
    )
    .await;
    let sid = start_native_session(&app, &seeded, "res-lk", "tab-lk").await?;
    sqlx::query(
        "UPDATE exam_sessions SET requires_token_reentry = TRUE, absent_since = $2 WHERE id = $1",
    )
    .bind(sid)
    .bind(jiff_sqlx::Timestamp::from(
        Timestamp::now() - SignedDuration::from_secs(30),
    ))
    .execute(&pool)
    .await?;

    let mut locker_tx = pool.begin().await?;
    sqlx::query("SELECT id FROM exam_sessions WHERE id = $1 FOR UPDATE")
        .bind(sid)
        .fetch_one(&mut *locker_tx)
        .await?;

    let code = code_for(seeded.activity, Timestamp::now());
    let app_res = app.clone();
    let uri = format!("/student-exams/{sid}/resume");
    let resume_handle = tokio::spawn(async move {
        req_json(
            &app_res,
            Method::POST,
            &uri,
            "res-lk",
            &[],
            Some(json!({"accessCode": code, "deviceId": "tab-lk"})),
        )
        .await
        .map_err(|e| e.to_string())
    });

    tokio::time::sleep(Duration::from_millis(120)).await;
    sqlx::query("UPDATE exam_sessions SET locked_by_violation = TRUE WHERE id = $1")
        .bind(sid)
        .execute(&mut *locker_tx)
        .await?;
    locker_tx.commit().await?;

    let (st_res, body_res) = resume_handle.await??;
    assert_eq!(st_res, StatusCode::FORBIDDEN);
    assert_eq!(body_res["code"], "SESSION_LOCKED_BY_VIOLATION");

    let row = sqlx::query(
        "SELECT locked_by_violation, requires_token_reentry, absent_since
         FROM exam_sessions WHERE id = $1",
    )
    .bind(sid)
    .fetch_one(&pool)
    .await?;
    assert!(row.get::<bool, _>("locked_by_violation"));
    assert!(row.get::<bool, _>("requires_token_reentry"));
    assert!(
        row.get::<Option<jiff_sqlx::Timestamp>, _>("absent_since")
            .is_some()
    );
    Ok(())
}
