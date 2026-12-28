mod common;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use common::teaching_assignment;
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_sessions::router;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::cache::TtlCache;
use service_kit::error::AppError;
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::service_client::ServiceClient;
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tokio::sync::Semaphore;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestError = Box<dyn std::error::Error>;

const PROVISIONING: &str = "prov-123";
const TEACHER: &[&str] = &["exam-sessions.read", "exam-sessions.release"];

struct NoStorage;

#[async_trait]
impl ObjectStoragePort for NoStorage {
    async fn put(&self, _: &str, _: Vec<u8>, _: &str) -> Result<(), AppError> {
        Err(AppError::internal("no storage in this test"))
    }

    async fn get(&self, _: &str) -> Result<StoredObject, AppError> {
        Err(AppError::internal("no storage in this test"))
    }

    async fn delete(&self, _: &str) -> Result<(), AppError> {
        Err(AppError::internal("no storage in this test"))
    }
}

struct School {
    app: Router,
    pool: PgPool,
    server: MockServer,
    subject: Uuid,
    classroom: Uuid,
    semester: Uuid,
}

struct Exam {
    schedule: Uuid,
    session: Uuid,
}

fn build_app(pool: PgPool, uri: &str) -> Result<Router, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let timeout = Duration::from_secs(3);
    let client = ServiceClient::new(http.clone(), PROVISIONING.to_owned(), timeout);
    let cache = IdentityCacheConfig {
        ttl: Duration::ZERO,
        ..IdentityCacheConfig::default()
    };
    let state = ExamState {
        pool,
        tz: jakarta_tz(),
        access_code_secret: "secret-at-least-thirty-two-chars!!".to_owned(),
        allowed_origins: Vec::new(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            uri,
            PROVISIONING.to_owned(),
            cache,
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            uri,
            PROVISIONING.to_owned(),
            timeout,
        )),
        storage: Arc::new(NoStorage),
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), uri.to_owned())),
        employee: Arc::new(HttpEmployeeLookup::new(client.clone(), uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client.clone(), uri.to_owned())),
        score_publisher: Arc::new(HttpScorePublisher::new(client, uri)),
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    };
    Ok(router().with_state(state))
}

impl School {
    async fn new(pool: PgPool) -> Result<Self, TestError> {
        let server = MockServer::start().await;
        for (route, answer) in [
            ("/audit-logs", json!({ "ok": true })),
            ("/students/by-ids", json!([])),
            ("/profiles/by-ids", json!([])),
            ("/students/participant-numbers/lookup", json!([])),
        ] {
            Mock::given(method("POST"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": answer })))
                .mount(&server)
                .await;
        }
        Ok(Self {
            app: build_app(pool.clone(), &server.uri())?,
            pool,
            server,
            subject: Uuid::new_v4(),
            classroom: Uuid::new_v4(),
            semester: Uuid::new_v4(),
        })
    }

    async fn sign_in(&self, token: &str, permissions: &[&str]) -> Uuid {
        let (user, employee) = (Uuid::new_v4(), Uuid::new_v4());
        Mock::given(method("POST"))
            .and(path("/auth/introspect"))
            .and(body_json(json!({ "token": token })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "active": true,
                    "userId": user,
                    "username": token,
                    "sessionId": "s",
                    "roles": [],
                    "permissions": permissions
                }
            })))
            .mount(&self.server)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/employees/by-user/{user}")))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "data": { "employeeId": employee } })),
            )
            .mount(&self.server)
            .await;
        let lesson = teaching_assignment(self.subject, self.classroom, Uuid::new_v4());
        Mock::given(method("GET"))
            .and(path("/teaching-assignments/by-employee"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [lesson] })))
            .mount(&self.server)
            .await;
        user
    }

    async fn running_exam(&self, author: Uuid, exam_type: &str) -> Result<Exam, sqlx::Error> {
        let (package, schedule, session) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let start = Timestamp::now() - SignedDuration::from_mins(10);
        let end = jiff_sqlx::Timestamp::from(start + SignedDuration::from_mins(100));
        let start = jiff_sqlx::Timestamp::from(start);
        sqlx::query(
            "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
             VALUES ($1, 'Paket', $2, $3, 'LOCKED', $4)",
        )
        .bind(package)
        .bind(self.subject)
        .bind(Uuid::new_v4())
        .bind(author)
        .execute(&self.pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_schedules
             (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at,
              duration_minutes, type, kind, status, created_by_id)
             VALUES ($1, $2, 'ONLINE', $3, $4, $5, $6, 60, $7, 'REGULAR', 'SCHEDULED', $8)",
        )
        .bind(schedule)
        .bind(package)
        .bind(self.classroom)
        .bind(self.semester)
        .bind(start)
        .bind(end)
        .bind(exam_type)
        .bind(author)
        .execute(&self.pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_sessions
             (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at,
              deadline, finalize_at, status)
             VALUES ($1, $2, $3, $4, 'phone', 'seed', $5, $6, $6, 'IN_PROGRESS')",
        )
        .bind(session)
        .bind(schedule)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .execute(&self.pool)
        .await?;
        Ok(Exam { schedule, session })
    }

    async fn seat_in_room(&self, exam: &Exam) -> Result<(), sqlx::Error> {
        let (event, room) = (Uuid::new_v4(), Uuid::new_v4());
        sqlx::query(
            "INSERT INTO exam_events (id, name, type, semester_id, starts_at, ends_at, created_by_id)
             VALUES ($1, 'ASAS', 'FINAL', $2, now(), now(), $3)",
        )
        .bind(event)
        .bind(self.semester)
        .bind(Uuid::new_v4())
        .execute(&self.pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_rooms (id, event_id, code, name, capacity)
             VALUES ($1, $2, 'R1', 'Ruang 1', 30)",
        )
        .bind(room)
        .bind(event)
        .execute(&self.pool)
        .await?;
        sqlx::query("UPDATE exam_sessions SET room_id = $1 WHERE id = $2")
            .bind(room)
            .bind(exam.session)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn call(
        &self,
        token: &str,
        verb: Method,
        uri: &str,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), TestError> {
        let request = Request::builder()
            .method(verb)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))?;
        let answer = self.app.clone().oneshot(request).await?;
        let status = answer.status();
        let bytes = to_bytes(answer.into_body(), usize::MAX).await?;
        Ok((status, serde_json::from_slice(&bytes)?))
    }

    async fn offered(&self, token: &str, exam: &Exam) -> Result<bool, TestError> {
        let uri = format!("/exam-schedules/{}/sessions", exam.schedule);
        let (status, body) = self.call(token, Method::GET, &uri, None).await?;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["data"][0]["canRelease"]
            .as_bool()
            .ok_or_else(|| format!("no canRelease in {body}").into())
    }

    async fn release(&self, token: &str, exam: &Exam) -> Result<StatusCode, TestError> {
        let uri = format!("/exam-sessions/{}/release", exam.session);
        let reason = json!({ "reason": "Ponsel siswa mati" });
        Ok(self.call(token, Method::POST, &uri, Some(reason)).await?.0)
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_teacher_releases_a_device_in_an_own_daily_exam(pool: PgPool) -> Result<(), TestError> {
    let school = School::new(pool).await?;
    let teacher = school.sign_in("teacher", TEACHER).await;
    for exam_type in ["DAILY", "ASSIGNMENT"] {
        let exam = school.running_exam(teacher, exam_type).await?;
        assert!(school.offered("teacher", &exam).await?, "{exam_type}");
        let status = school.release("teacher", &exam).await?;
        assert_eq!(status, StatusCode::CREATED, "{exam_type}");
        let (device, released_by): (Option<String>, Option<Uuid>) =
            sqlx::query_as("SELECT device_id, released_by_id FROM exam_sessions WHERE id = $1")
                .bind(exam.session)
                .fetch_one(&school.pool)
                .await?;
        assert_eq!((device, released_by), (None, Some(teacher)));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_teacher_releases_nothing_outside_an_own_daily_exam(
    pool: PgPool,
) -> Result<(), TestError> {
    let school = School::new(pool).await?;
    let teacher = school.sign_in("teacher", TEACHER).await;
    let colleague = school.running_exam(Uuid::new_v4(), "DAILY").await?;
    let midterm = school.running_exam(teacher, "MIDTERM").await?;
    let last = school.running_exam(teacher, "FINAL").await?;
    let seated = school.running_exam(teacher, "DAILY").await?;
    school.seat_in_room(&seated).await?;
    for (case, exam) in [
        ("colleague", colleague),
        ("midterm", midterm),
        ("final", last),
        ("seated", seated),
    ] {
        assert!(!school.offered("teacher", &exam).await?, "{case}");
        let status = school.release("teacher", &exam).await?;
        assert_eq!(status, StatusCode::FORBIDDEN, "{case}");
    }
    let bound: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM exam_sessions WHERE device_id IS NOT NULL AND released_at IS NULL",
    )
    .fetch_one(&school.pool)
    .await?;
    assert_eq!(bound, 4);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_release_is_offered_only_when_it_would_work(pool: PgPool) -> Result<(), TestError> {
    let school = School::new(pool).await?;
    let reader = school.sign_in("reader", &["exam-sessions.read"]).await;
    let own = school.running_exam(reader, "DAILY").await?;
    assert!(!school.offered("reader", &own).await?);
    assert_eq!(school.release("reader", &own).await?, StatusCode::FORBIDDEN);

    let everything = [TEACHER, &["exam-rooms.manage-all", "exam-events.read"]].concat();
    school.sign_in("operator", &everything).await;
    let seated = school.running_exam(reader, "FINAL").await?;
    school.seat_in_room(&seated).await?;
    assert!(school.offered("operator", &own).await?);
    assert!(school.offered("operator", &seated).await?);

    sqlx::query("UPDATE exam_sessions SET status = 'SUBMITTED', submitted_at = now()")
        .execute(&school.pool)
        .await?;
    assert!(!school.offered("operator", &own).await?);
    assert_eq!(
        school.release("operator", &own).await?,
        StatusCode::CONFLICT
    );
    Ok(())
}
