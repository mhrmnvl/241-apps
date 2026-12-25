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
use exam_service::modules::exam_offline::domain::OFFLINE_IMPORT_MAX_BYTES;
use exam_service::modules::exam_offline::sheet_parser::parse_score_sheet;
use exam_service::modules::exam_offline::{
    ExamOfflineApi, bulk_router, publish_pending_offline_scores, router, upload_router,
};
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::envelope_rejection;
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use service_clients::assessment::ReceiveExamScoreRequest;
use sqlx::{PgPool, Row};
use tokio::sync::{Notify, Semaphore};
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, body_string_contains, method, path, query_param};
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
    router()
        .merge(bulk_router())
        .merge(upload_router())
        .layer(axum::middleware::map_response(envelope_rejection))
        .with_state(state)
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

async fn upload_file(
    app: &Router,
    uri: &str,
    token: &str,
    filename: &str,
    bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "OFFLINEBOUNDARY";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&raw)?))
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

struct SeededOffline {
    semester_id: Uuid,
    grade_id: Uuid,
    subject_id: Uuid,
    classroom_id: Uuid,
    room_id: Uuid,
    schedule_id: Uuid,
    online_schedule_id: Uuid,
    ani: Uuid,
    budi: Uuid,
    citra: Uuid,
    u_ani: Uuid,
    u_budi: Uuid,
    u_citra: Uuid,
}

async fn seed_event_and_seats(
    pool: &PgPool,
    w: &SeededOffline,
    event_id: Uuid,
    actor_id: Uuid,
    now: Timestamp,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO exam_events (id, semester_id, name, type, starts_at, ends_at, status, created_by_id)
         VALUES ($1, $2, 'ASTS Ganjil', 'MIDTERM', $3, $4, 'ACTIVE', $5)",
    )
    .bind(event_id)
    .bind(w.semester_id)
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(24)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(24)))
    .bind(actor_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_rooms (id, event_id, code, name, capacity)
         VALUES ($1, $2, 'R-01', 'Ruang 1', 30)",
    )
    .bind(w.room_id)
    .bind(event_id)
    .execute(pool)
    .await?;
    for (idx, sid) in [w.ani, w.budi, w.citra].iter().enumerate() {
        sqlx::query(
            "INSERT INTO exam_room_seats (room_id, event_id, student_id, classroom_id, seat_number)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(w.room_id)
        .bind(event_id)
        .bind(*sid)
        .bind(w.classroom_id)
        .bind(i32::try_from(idx + 1).unwrap_or(1))
        .execute(pool)
        .await?;
    }
    Ok(())
}

async fn seed_offline_schedule(
    pool: &PgPool,
    w: &SeededOffline,
    event_id: Uuid,
    actor_id: Uuid,
    now: Timestamp,
) -> Result<(), sqlx::Error> {
    let activity_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, event_id, grade_id, subject_id, type, policy, starts_at, ends_at,
          duration_minutes, delivery_mode, offline_kind, max_score, status, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'MIDTERM', '{}'::jsonb, $6, $7, 90, 'OFFLINE', 'WRITTEN', 50, 'ACTIVE', $8)",
    )
    .bind(activity_id)
    .bind(w.semester_id)
    .bind(event_id)
    .bind(w.grade_id)
    .bind(w.subject_id)
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(2)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(2)))
    .bind(actor_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, event_id, starts_at, ends_at,
          duration_minutes, type, activity_id, created_by_id)
         VALUES ($1, NULL, 'OFFLINE', $2, $3, $4, $5, $6, 90, 'MIDTERM', $7, $8)",
    )
    .bind(w.schedule_id)
    .bind(w.classroom_id)
    .bind(w.semester_id)
    .bind(event_id)
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(2),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(2),
    ))
    .bind(activity_id)
    .bind(actor_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_online_schedule(
    pool: &PgPool,
    w: &SeededOffline,
    actor_id: Uuid,
    now: Timestamp,
) -> Result<(), sqlx::Error> {
    let pkg_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, 'Online', $2, $3, 'LOCKED', $4)",
    )
    .bind(pkg_id)
    .bind(w.subject_id)
    .bind(w.grade_id)
    .bind(actor_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at,
          duration_minutes, type, created_by_id)
         VALUES ($1, $2, 'ONLINE', $3, $4, $5, $6, 90, 'DAILY', $7)",
    )
    .bind(w.online_schedule_id)
    .bind(pkg_id)
    .bind(w.classroom_id)
    .bind(w.semester_id)
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(2),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(2),
    ))
    .bind(actor_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_offline_world(pool: &PgPool, actor_id: Uuid) -> Result<SeededOffline, sqlx::Error> {
    let event_id = Uuid::new_v4();
    let now = exam_service::shared::trunc_micros(Timestamp::now());
    let w = SeededOffline {
        semester_id: Uuid::new_v4(),
        grade_id: Uuid::new_v4(),
        subject_id: Uuid::new_v4(),
        classroom_id: Uuid::new_v4(),
        room_id: Uuid::new_v4(),
        schedule_id: Uuid::new_v4(),
        online_schedule_id: Uuid::new_v4(),
        ani: Uuid::new_v4(),
        budi: Uuid::new_v4(),
        citra: Uuid::new_v4(),
        u_ani: Uuid::new_v4(),
        u_budi: Uuid::new_v4(),
        u_citra: Uuid::new_v4(),
    };
    seed_event_and_seats(pool, &w, event_id, actor_id, now).await?;
    seed_offline_schedule(pool, &w, event_id, actor_id, now).await?;
    seed_online_schedule(pool, &w, actor_id, now).await?;
    Ok(w)
}

async fn mark_absent(
    pool: &PgPool,
    room_id: Uuid,
    schedule_id: Uuid,
    student_id: Uuid,
    actor_id: Uuid,
) -> Result<(), sqlx::Error> {
    let report_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_room_reports (id, room_id, supervisor_slot_id, status)
         VALUES ($1, $2, $3, 'SUBMITTED')",
    )
    .bind(report_id)
    .bind(room_id)
    .bind(Uuid::new_v4())
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_room_report_absences (report_id, student_id, schedule_id, reason, recorded_by_id)
         VALUES ($1, $2, $3, 'SICK', $4)",
    )
    .bind(report_id)
    .bind(student_id)
    .bind(schedule_id)
    .bind(actor_id)
    .execute(pool)
    .await?;
    Ok(())
}

async fn mount_academic_peers(server: &MockServer, w: &SeededOffline, year_id: Uuid) {
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": w.semester_id, "academicYearId": year_id, "typeCode": "ODD" }
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/subjects/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": w.subject_id, "name": "Tafsir" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": w.classroom_id, "gradeId": w.grade_id, "academicYearId": year_id, "code": "7A", "name": "VII A" }]
        })))
        .mount(server)
        .await;
}

async fn mount_offline_peers(server: &MockServer, w: &SeededOffline, year_id: Uuid) {
    mount_academic_peers(server, w, year_id).await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": w.ani, "userId": w.u_ani, "nis": "2001" },
                { "id": w.budi, "userId": w.u_budi, "nis": "2002" },
                { "id": w.citra, "userId": w.u_citra, "nis": "2003" }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": w.u_ani, "name": "Ani" },
                { "userId": w.u_budi, "name": "Budi" },
                { "userId": w.u_citra, "name": "Citra" }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "studentId": w.ani, "number": "7-001" },
                { "studentId": w.budi, "number": "7-002" },
                { "studentId": w.citra, "number": "7-003" }
            ]
        })))
        .mount(server)
        .await;
}

#[test]
fn openapi_registers_all_6_offline_operations_and_routers_merge_cleanly() -> TestResult {
    let doc = ExamOfflineApi::openapi();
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
            "GET /exam-offline/schedules",
            "GET /exam-offline/schedules/{id}/roster",
            "GET /exam-offline/schedules/{id}/sheet",
            "POST /exam-offline/schedules/{id}/import",
            "POST /exam-offline/schedules/{id}/publish",
            "PUT /exam-offline/schedules/{id}/students/{studentId}",
        ]
    );
    let save_req = &json_val["components"]["schemas"]["SaveOfflineScoreRequest"];
    let req_fields = save_req["required"]
        .as_array()
        .ok_or("missing SaveOfflineScoreRequest.required")?;
    assert!(
        req_fields.iter().any(|v| v == "rawScore"),
        "expected rawScore in required: {save_req}"
    );
    let _merged = router().merge(bulk_router()).merge(upload_router());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn offline_endpoints_cover_all_6_ops_and_legacy_conflict_and_limit_codes(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let teacher_id = Uuid::new_v4();
    let other_teacher_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let other_emp_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();

    let w = seed_offline_world(&pool, teacher_id).await?;
    mark_absent(&pool, w.room_id, w.schedule_id, w.budi, teacher_id).await?;

    mount_identity(
        &server,
        "teacher",
        teacher_id,
        &["exam-grading.read", "exam-grading.grade"],
    )
    .await;
    mount_identity(
        &server,
        "other",
        other_teacher_id,
        &["exam-grading.read", "exam-grading.grade"],
    )
    .await;
    mount_offline_peers(&server, &w, year_id).await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{teacher_id}")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "employeeId": emp_id } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", emp_id.to_string()))
        .and(query_param("semesterId", w.semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [common::teaching_assignment(w.subject_id, w.classroom_id, w.grade_id)]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{other_teacher_id}")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "employeeId": other_emp_id } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", other_emp_id.to_string()))
        .and(query_param("semesterId", w.semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&server)
        .await;

    let app = make_app(make_state(pool.clone(), &server.uri(), None)?);

    let (st, schedules) = req_json(
        &app,
        Method::GET,
        "/exam-offline/schedules",
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        schedules["data"][0]["scheduleId"],
        w.schedule_id.to_string()
    );
    assert_eq!(
        schedules["data"][0]["semesterId"],
        w.semester_id.to_string()
    );
    assert_eq!(schedules["data"][0]["examType"], "MIDTERM");
    assert_eq!(schedules["data"][0]["registered"], 3);
    assert_eq!(schedules["data"][0]["absent"], 1);
    assert_eq!(schedules["data"][0]["missing"], 2);

    let (st, err_online) = req_json(
        &app,
        Method::GET,
        &format!("/exam-offline/schedules/{}/roster", w.online_schedule_id),
        Some("teacher"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(err_online["code"], "SCHEDULE_NOT_OFFLINE");

    let (st, _) = req_json(
        &app,
        Method::GET,
        &format!("/exam-offline/schedules/{}/roster", w.schedule_id),
        Some("other"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);

    let (st, saved_ani) = req_json(
        &app,
        Method::PUT,
        &format!(
            "/exam-offline/schedules/{}/students/{}",
            w.schedule_id, w.ani
        ),
        Some("teacher"),
        Some(json!({ "rawScore": 42.5, "note": "rapi" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(saved_ani["data"]["status"], "SCORED");
    assert_eq!(saved_ani["data"]["rawScore"], 42.5);
    assert_eq!(saved_ani["data"]["note"], "rapi");

    let (st, _) = req_json(
        &app,
        Method::PUT,
        &format!(
            "/exam-offline/schedules/{}/students/{}",
            w.schedule_id, w.budi
        ),
        Some("teacher"),
        Some(json!({ "rawScore": 30 })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);

    sqlx::query(
        "UPDATE exam_offline_results SET publication_status = 'SENT'
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .execute(&pool)
    .await?;
    let (st, err_pub) = req_json(
        &app,
        Method::PUT,
        &format!(
            "/exam-offline/schedules/{}/students/{}",
            w.schedule_id, w.ani
        ),
        Some("teacher"),
        Some(json!({ "rawScore": null })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(err_pub["code"], "OFFLINE_SCORE_PUBLISHED");

    let (st, edited_ani) = req_json(
        &app,
        Method::PUT,
        &format!(
            "/exam-offline/schedules/{}/students/{}",
            w.schedule_id, w.ani
        ),
        Some("teacher"),
        Some(json!({ "rawScore": 45.0 })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(edited_ani["data"]["publication"], "PENDING");
    assert_eq!(edited_ani["data"]["note"], "rapi");

    let sheet_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/exam-offline/schedules/{}/sheet", w.schedule_id))
        .header(header::AUTHORIZATION, "Bearer teacher")
        .body(Body::empty())?;
    let sheet_resp = app.clone().oneshot(sheet_req).await?;
    assert_eq!(sheet_resp.status(), StatusCode::OK);
    assert_eq!(
        sheet_resp
            .headers()
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        sheet_resp
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        sheet_resp
            .headers()
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"score-sheet-tafsir-vii-a.xlsx\"")
    );
    let sheet_bytes = to_bytes(sheet_resp.into_body(), usize::MAX).await?;
    let parsed_rows = parse_score_sheet(&sheet_bytes, "score-sheet-tafsir-vii-a.xlsx")?;
    assert_eq!(parsed_rows.len(), 3);

    let (st, err_missing) = req_json(
        &app,
        Method::POST,
        &format!("/exam-offline/schedules/{}/publish", w.schedule_id),
        Some("teacher"),
        Some(json!({ "confirmMissing": false })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(err_missing["code"], "OFFLINE_SCORES_MISSING");

    let (st, imp_res) = upload_file(
        &app,
        &format!("/exam-offline/schedules/{}/import", w.schedule_id),
        "teacher",
        "nilai.csv",
        b"No. Peserta,Score,Note\n7-001,44,'=1+1\n7-002,TIDAK HADIR,\n7-003,,\n",
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(imp_res["data"]["saved"], 1);
    assert_eq!(imp_res["data"]["skipped"].as_array().map(Vec::len), Some(2));
    let ani_note: String = sqlx::query_scalar(
        "SELECT note FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .fetch_one(&pool)
    .await?;
    assert_eq!(ani_note, "=1+1");

    let oversize = vec![b'a'; OFFLINE_IMPORT_MAX_BYTES + 1];
    let (st, err_413) = upload_file(
        &app,
        &format!("/exam-offline/schedules/{}/import", w.schedule_id),
        "teacher",
        "big.csv",
        &oversize,
    )
    .await?;
    assert_eq!(st, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(err_413["code"], "FILE_TOO_LARGE");

    let (st, pub_ok) = req_json(
        &app,
        Method::POST,
        &format!("/exam-offline/schedules/{}/publish", w.schedule_id),
        Some("teacher"),
        Some(json!({ "confirmMissing": true })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(pub_ok["data"]["queued"], 1);
    assert_eq!(pub_ok["data"]["missing"], 1);
    assert_eq!(pub_ok["data"]["absent"], 1);
    Ok(())
}

async fn mount_enrollments_and_seed_pending(
    server: &MockServer,
    pool: &PgPool,
    w: &SeededOffline,
    actor_id: Uuid,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let (enr_ani, enr_citra) = (Uuid::new_v4(), Uuid::new_v4());
    for (stu, enr) in [(w.ani, enr_ani), (w.citra, enr_citra)] {
        let active = format!("/student-enrollments/active/by-student/{stu}");
        Mock::given(method("GET"))
            .and(path(active))
            .and(query_param("semesterId", w.semester_id.to_string()))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "id": enr,
                    "studentId": stu,
                    "classroomId": w.classroom_id,
                    "semesterId": w.semester_id
                }
            })))
            .mount(server)
            .await;
    }
    let t0 = exam_service::shared::trunc_micros(Timestamp::now() - SignedDuration::from_mins(10));
    sqlx::query(
        "INSERT INTO exam_offline_results
         (schedule_id, student_id, raw_score, note, entered_by_id, entered_at, publication_status)
         VALUES ($1, $2, 42.5, '', $5, $6, 'PENDING'),
                ($1, $3, 30.0, '', $5, $6, 'PENDING'),
                ($1, $4, 35.0, '', $5, $6, 'PENDING')",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .bind(w.budi)
    .bind(w.citra)
    .bind(actor_id)
    .bind(jiff_sqlx::Timestamp::from(t0))
    .execute(pool)
    .await?;
    Ok((enr_ani, enr_citra))
}

#[sqlx::test(migrations = "./migrations")]
async fn publish_pending_offline_scores_handles_sent_retry_failed_and_absences(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let actor_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let w = seed_offline_world(&pool, actor_id).await?;
    mark_absent(&pool, w.room_id, w.schedule_id, w.budi, actor_id).await?;
    mount_offline_peers(&server, &w, year_id).await;
    let (enr_ani, enr_citra) =
        mount_enrollments_and_seed_pending(&server, &pool, &w, actor_id).await?;

    Mock::given(method("POST"))
        .and(path("/exam-scores"))
        .and(body_string_contains(enr_ani.to_string()))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/exam-scores"))
        .and(body_string_contains(enr_ani.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {} })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/exam-scores"))
        .and(body_string_contains(enr_citra.to_string()))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({ "message": "Bad score" })))
        .expect(1)
        .mount(&server)
        .await;

    let state = make_state(pool.clone(), &server.uri(), None)?;
    let t1 = exam_service::shared::trunc_micros(Timestamp::now());
    assert_eq!(publish_pending_offline_scores(&state, t1).await?, 3);

    let (ani_st, ani_att): (Option<String>, i32) = sqlx::query_as(
        "SELECT publication_status, publication_attempts FROM exam_offline_results
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .fetch_one(&pool)
    .await?;
    assert_eq!(ani_st.as_deref(), Some("PENDING"));
    assert_eq!(ani_att, 1);

    let (citra_st, budi_st, budi_err): (Option<String>, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT
                (SELECT publication_status FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $2),
                (SELECT publication_status FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $3),
                (SELECT publication_error FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $3)",
        )
        .bind(w.schedule_id)
        .bind(w.citra)
        .bind(w.budi)
        .fetch_one(&pool)
        .await?;
    assert_eq!(citra_st.as_deref(), Some("FAILED"));
    assert_eq!(budi_st.as_deref(), Some("FAILED"));
    assert_eq!(budi_err.as_deref(), Some("student was absent"));

    assert_eq!(
        publish_pending_offline_scores(&state, t1 + SignedDuration::from_mins(1)).await?,
        0
    );
    assert_eq!(
        publish_pending_offline_scores(&state, t1 + SignedDuration::from_mins(3)).await?,
        1
    );
    let ani_final: Option<String> = sqlx::query_scalar(
        "SELECT publication_status FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .fetch_one(&pool)
    .await?;
    assert_eq!(ani_final.as_deref(), Some("SENT"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_offline_edit_during_inflight_publish_preserves_pending_cas(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let (admin_id, year_id) = (Uuid::new_v4(), Uuid::new_v4());
    let w = seed_offline_world(&pool, admin_id).await?;

    mount_identity(&server, "admin", admin_id, &["exam-grading.manage-all"]).await;
    mount_offline_peers(&server, &w, year_id).await;
    let active = format!("/student-enrollments/active/by-student/{}", w.ani);
    Mock::given(method("GET"))
        .and(path(active))
        .and(query_param("semesterId", w.semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": Uuid::new_v4(),
                "studentId": w.ani,
                "classroomId": w.classroom_id,
                "semesterId": w.semester_id
            }
        })))
        .mount(&server)
        .await;

    let t0 = exam_service::shared::trunc_micros(Timestamp::now() - SignedDuration::from_mins(5));
    sqlx::query(
        "INSERT INTO exam_offline_results
         (schedule_id, student_id, raw_score, note, entered_by_id, entered_at, publication_status)
         VALUES ($1, $2, 40.0, '', $3, $4, 'PENDING')",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .bind(admin_id)
    .bind(jiff_sqlx::Timestamp::from(t0))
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
    let handle = tokio::spawn(async move { publish_pending_offline_scores(&pub_state, t1).await });

    tokio::time::timeout(Duration::from_secs(5), publisher.entered.notified()).await?;

    let (st, _) = req_json(
        &app,
        Method::PUT,
        &format!(
            "/exam-offline/schedules/{}/students/{}",
            w.schedule_id, w.ani
        ),
        Some("admin"),
        Some(json!({ "rawScore": 48.0, "note": "revisi" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    publisher.release.notify_one();
    assert_eq!(handle.await??, 1);

    let mid = sqlx::query(
        "SELECT publication_status, raw_score, sent_at FROM exam_offline_results
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        mid.get::<Option<String>, _>("publication_status")
            .as_deref(),
        Some("PENDING")
    );
    assert_eq!(mid.get::<Option<f64>, _>("raw_score"), Some(48.0));
    assert!(
        mid.get::<Option<jiff_sqlx::Timestamp>, _>("sent_at")
            .is_none()
    );

    publisher.disarm_with(PublishOutcome::Sent);
    assert_eq!(
        publish_pending_offline_scores(
            &state,
            exam_service::shared::trunc_micros(Timestamp::now())
        )
        .await?,
        1
    );
    let after = sqlx::query(
        "SELECT publication_status, sent_at FROM exam_offline_results
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        after
            .get::<Option<String>, _>("publication_status")
            .as_deref(),
        Some("SENT")
    );
    assert!(
        after
            .get::<Option<jiff_sqlx::Timestamp>, _>("sent_at")
            .is_some()
    );
    let payloads = publisher.sent_payloads();
    assert_eq!(payloads.len(), 2);
    assert_eq!(payloads[0].raw_score, 40.0);
    assert_eq!(payloads[1].raw_score, 48.0);
    Ok(())
}

async fn wait_for_pg_lock(pool: &PgPool) -> Result<(), sqlx::Error> {
    for _ in 0..200 {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS(
                SELECT 1 FROM pg_stat_activity
                WHERE datname = current_database()
                  AND pid <> pg_backend_pid()
                  AND wait_event IN ('advisory', 'transactionid')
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
async fn put_offline_score_requires_raw_score_and_preserves_existing_score(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let w = seed_offline_world(&pool, admin_id).await?;
    mount_identity(&server, "admin", admin_id, &["exam-grading.manage-all"]).await;
    mount_offline_peers(&server, &w, year_id).await;
    let app = make_app(make_state(pool.clone(), &server.uri(), None)?);
    let url = format!(
        "/exam-offline/schedules/{}/students/{}",
        w.schedule_id, w.ani
    );

    let (st, _) = req_json(
        &app,
        Method::PUT,
        &url,
        Some("admin"),
        Some(json!({ "rawScore": 41.5, "note": "awal" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    for bad in [json!({}), json!({ "note": "catatan" })] {
        let (st, body) = req_json(&app, Method::PUT, &url, Some("admin"), Some(bad)).await?;
        assert_eq!((st.as_u16(), &body["code"]), (422, &json!("INVALID_BODY")));
        let (score, note): (Option<f64>, String) = sqlx::query_as(
            "SELECT raw_score, note FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $2",
        )
        .bind(w.schedule_id)
        .bind(w.ani)
        .fetch_one(&pool)
        .await?;
        assert_eq!(score, Some(41.5));
        assert_eq!(note, "awal");
    }

    let empty = json!({ "rawScore": null });
    let (st, cleared) = req_json(&app, Method::PUT, &url, Some("admin"), Some(empty)).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(cleared["data"]["rawScore"], Value::Null);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_first_insert_put_preserves_note_under_advisory_xact_lock(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();
    let w = seed_offline_world(&pool, admin_id).await?;
    mount_identity(&server, "admin", admin_id, &["exam-grading.manage-all"]).await;
    mount_offline_peers(&server, &w, year_id).await;
    let app = make_app(make_state(pool.clone(), &server.uri(), None)?);

    let mut tx_a = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(w.schedule_id.to_string())
        .bind(w.ani.to_string())
        .execute(&mut *tx_a)
        .await?;
    sqlx::query(
        "INSERT INTO exam_offline_results
         (schedule_id, student_id, raw_score, note, entered_by_id, entered_at)
         VALUES ($1, $2, 40.0, 'catatan penting', $3, now())",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .bind(admin_id)
    .execute(&mut *tx_a)
    .await?;

    let app_b = app.clone();
    let url_ani = format!(
        "/exam-offline/schedules/{}/students/{}",
        w.schedule_id, w.ani
    );
    let task_b = tokio::spawn(async move {
        req_json(
            &app_b,
            Method::PUT,
            &url_ani,
            Some("admin"),
            Some(json!({ "rawScore": 42.0 })),
        )
        .await
        .map(|(st, _)| st)
        .map_err(|err| err.to_string())
    });

    wait_for_pg_lock(&pool).await?;
    tx_a.commit().await?;
    let st_b = task_b.await?.map_err(std::io::Error::other)?;
    assert_eq!(st_b, StatusCode::OK);

    let (score, note): (Option<f64>, String) = sqlx::query_as(
        "SELECT raw_score, note FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.ani)
    .fetch_one(&pool)
    .await?;
    assert_eq!(score, Some(42.0));
    assert_eq!(note, "catatan penting");

    let url_citra = format!(
        "/exam-offline/schedules/{}/students/{}",
        w.schedule_id, w.citra
    );
    let (r1, r2) = tokio::join!(
        req_json(
            &app,
            Method::PUT,
            &url_citra,
            Some("admin"),
            Some(json!({ "rawScore": 35.0, "note": "dari guru" })),
        ),
        req_json(
            &app,
            Method::PUT,
            &url_citra,
            Some("admin"),
            Some(json!({ "rawScore": 36.0 })),
        )
    );
    assert_eq!(r1?.0, StatusCode::OK);
    assert_eq!(r2?.0, StatusCode::OK);
    let citra_note: String = sqlx::query_scalar(
        "SELECT note FROM exam_offline_results WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(w.schedule_id)
    .bind(w.citra)
    .fetch_one(&pool)
    .await?;
    assert_eq!(citra_note, "dari guru");
    Ok(())
}
