use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_rooms::{
    ExamRoomsApi, bulk_router, events_router, list_absences_by_schedule_student,
    list_absences_by_schedule_students, participant_numbers_router, rooms_router,
    upload_10mb_router,
};
use exam_service::modules::exam_schedules::MakeupReason;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::{DEFAULT_BODY_LIMIT_BYTES, body_limit_layer};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::{Barrier, Mutex, Notify, Semaphore};
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, Request as WiremockRequest, Respond, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SECRET: &str = "secret-at-least-thirty-two-chars!!";
const BOUNDARY: &str = "EXAMROOMPART2BOUNDARY";
const UPLOAD_11_MIB: usize = 11 * 1024 * 1024;
const PDF_BYTES: &[u8] = b"%PDF-1.7 berita acara scan";
const JPG_BYTES: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
const PNG_BYTES: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];

#[derive(Default)]
struct RecordingStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
    deleted: Mutex<Vec<String>>,
    put_barrier: Mutex<Option<Arc<Barrier>>>,
    on_put_notify: Mutex<Option<Arc<Notify>>>,
    release_put: Mutex<Option<Arc<Notify>>>,
    fail_delete: Mutex<bool>,
}

impl RecordingStorage {
    async fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.objects.lock().await.keys().cloned().collect();
        keys.sort();
        keys
    }

    async fn deleted_keys(&self) -> Vec<String> {
        self.deleted.lock().await.clone()
    }
}

#[async_trait]
impl ObjectStoragePort for RecordingStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.objects.lock().await.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        let barrier = self.put_barrier.lock().await.clone();
        if let Some(b) = barrier {
            b.wait().await;
        }
        let notify = self.on_put_notify.lock().await.clone();
        let release = self.release_put.lock().await.clone();
        if let Some(n) = notify {
            n.notify_one();
        }
        if let Some(r) = release {
            r.notified().await;
        }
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
        self.deleted.lock().await.push(key.to_owned());
        if *self.fail_delete.lock().await {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

struct AuditRecorder {
    entries: Arc<Mutex<Vec<Value>>>,
}

impl Respond for AuditRecorder {
    fn respond(&self, request: &WiremockRequest) -> ResponseTemplate {
        if let Ok(parsed) = serde_json::from_slice::<Value>(&request.body)
            && let Ok(mut guard) = self.entries.try_lock()
        {
            guard.push(parsed);
        }
        ResponseTemplate::new(201).set_body_json(json!({ "data": null }))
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
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage,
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
    let standard = events_router()
        .merge(rooms_router())
        .merge(participant_numbers_router())
        .layer(DefaultBodyLimit::max(DEFAULT_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let bulk = bulk_router()
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024))
        .layer(body_limit_layer(2 * 1024 * 1024));
    let uploads = upload_10mb_router()
        .layer(DefaultBodyLimit::max(UPLOAD_11_MIB))
        .layer(body_limit_layer(UPLOAD_11_MIB));
    standard.merge(bulk).merge(uploads).with_state(state)
}

fn build_multipart(parts: &[(&str, Option<&str>, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, filename, data) in parts {
        out.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        if let Some(fname) = filename {
            out.extend_from_slice(
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"{fname}\"\r\n\r\n"
                )
                .as_bytes(),
            );
        } else {
            out.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
            );
        }
        out.extend_from_slice(data);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    out
}

async fn req_bytes(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: Option<&str>,
    content_type: Option<&str>,
    body: Vec<u8>,
) -> Result<(StatusCode, HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method_val).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    if let Some(ct) = content_type {
        builder = builder.header(header::CONTENT_TYPE, ct);
    }
    let req = builder.body(Body::from(body))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let raw = to_bytes(resp.into_body(), usize::MAX).await?.to_vec();
    Ok((status, headers, raw))
}

async fn req_json(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (ct, payload) = match body {
        Some(v) => (Some("application/json"), serde_json::to_vec(&v)?),
        None => (None, Vec::new()),
    };
    let (status, _, raw) = req_bytes(app, method_val, uri, token, ct, payload).await?;
    let parsed = if raw.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&raw)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&raw).into_owned()))
    };
    Ok((status, parsed))
}

async fn req_multipart(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: &str,
    parts: &[(&str, Option<&str>, &[u8])],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let ct = format!("multipart/form-data; boundary={BOUNDARY}");
    let payload = build_multipart(parts);
    let (status, _, raw) = req_bytes(app, method_val, uri, Some(token), Some(&ct), payload).await?;
    let parsed = if raw.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&raw)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&raw).into_owned()))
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

async fn mount_audit_recorder(server: &MockServer) -> Arc<Mutex<Vec<Value>>> {
    let entries = Arc::new(Mutex::new(Vec::new()));
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(AuditRecorder {
            entries: Arc::clone(&entries),
        })
        .mount(server)
        .await;
    entries
}

async fn mount_json_post(server: &MockServer, endpoint: &str, data: Value) {
    Mock::given(method("POST"))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .mount(server)
        .await;
}

async fn mount_directory_mocks(
    server: &MockServer,
    students: &[(Uuid, Uuid, &str, &str)],
    staff: &[(Uuid, &str)],
    classrooms: &[(Uuid, Uuid, &str)],
    subjects: &[(Uuid, &str)],
    numbers: &[(Uuid, &str)],
) {
    let student_rows: Vec<Value> = students
        .iter()
        .map(|(sid, uid, nis, _)| json!({ "id": sid, "userId": uid, "nis": nis }))
        .collect();
    mount_json_post(server, "/students/by-ids", Value::Array(student_rows)).await;
    let mut profile_rows: Vec<Value> = students
        .iter()
        .map(|(_, uid, _, name)| json!({ "userId": uid, "name": name }))
        .collect();
    for (uid, name) in staff {
        profile_rows.push(json!({ "userId": uid, "name": name }));
    }
    mount_json_post(server, "/profiles/by-ids", Value::Array(profile_rows)).await;
    let classroom_rows: Vec<Value> = classrooms
        .iter()
        .map(|(cid, gid, name)| {
            json!({ "id": cid, "gradeId": gid, "academicYearId": Uuid::new_v4(), "code": "7A", "name": name })
        })
        .collect();
    mount_json_post(server, "/classrooms/by-ids", Value::Array(classroom_rows)).await;
    let subject_rows: Vec<Value> = subjects
        .iter()
        .map(|(sid, name)| json!({ "id": sid, "name": name }))
        .collect();
    mount_json_post(server, "/subjects/by-ids", Value::Array(subject_rows)).await;
    let number_rows: Vec<Value> = numbers
        .iter()
        .map(|(sid, num)| json!({ "studentId": sid, "number": num }))
        .collect();
    mount_json_post(
        server,
        "/students/participant-numbers/lookup",
        Value::Array(number_rows),
    )
    .await;
}

async fn insert_event_db(
    pool: &PgPool,
    semester_id: Uuid,
    status: &str,
    starts_at: Timestamp,
    ends_at: Timestamp,
    actor_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_events (id, semester_id, name, type, starts_at, ends_at, status, created_by_id)
         VALUES ($1, $2, 'UAS Ganjil', 'FINAL', $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(semester_id)
    .bind(jiff_sqlx::Timestamp::from(starts_at))
    .bind(jiff_sqlx::Timestamp::from(ends_at))
    .bind(status)
    .bind(actor_id)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn insert_room_db(
    pool: &PgPool,
    event_id: Uuid,
    code: &str,
    name: &str,
    capacity: i32,
    tech: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_rooms (id, event_id, code, name, building, capacity, technician_user_id)
         VALUES ($1, $2, $3, $4, 'Gedung A', $5, $6)",
    )
    .bind(id)
    .bind(event_id)
    .bind(code)
    .bind(name)
    .bind(capacity)
    .bind(tech)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn insert_slot_db(
    pool: &PgPool,
    room_id: Uuid,
    starts_at: Timestamp,
    ends_at: Timestamp,
    scheduled: Option<Uuid>,
    actual: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_room_supervisors (id, room_id, starts_at, ends_at, scheduled_user_id, actual_user_id)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(room_id)
    .bind(jiff_sqlx::Timestamp::from(starts_at))
    .bind(jiff_sqlx::Timestamp::from(ends_at))
    .bind(scheduled)
    .bind(actual)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn insert_seat_db(
    pool: &PgPool,
    room_id: Uuid,
    event_id: Uuid,
    student_id: Uuid,
    classroom_id: Uuid,
    seat_number: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO exam_room_seats (room_id, event_id, student_id, classroom_id, seat_number)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(room_id)
    .bind(event_id)
    .bind(student_id)
    .bind(classroom_id)
    .bind(seat_number)
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_package_with_questions(
    pool: &PgPool,
    title: &str,
    subject_id: Uuid,
    grade_id: Uuid,
    actor_id: Uuid,
    question_count: i32,
) -> Result<Uuid, sqlx::Error> {
    let pkg_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, $2, $3, $4, 'LOCKED', $5)",
    )
    .bind(pkg_id)
    .bind(title)
    .bind(subject_id)
    .bind(grade_id)
    .bind(actor_id)
    .execute(pool)
    .await?;
    for idx in 1..=question_count {
        let qid = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO questions (id, package_id, subject_id, grade_id, author_employee_id, type, created_by_id)
             VALUES ($1, $2, $3, $4, $5, 'MULTIPLE_CHOICE', $6)",
        )
        .bind(qid)
        .bind(pkg_id)
        .bind(subject_id)
        .bind(grade_id)
        .bind(actor_id)
        .bind(actor_id)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_package_items (package_id, question_id, question_version, position)
             VALUES ($1, $2, 1, $3)",
        )
        .bind(pkg_id)
        .bind(qid)
        .bind(idx)
        .execute(pool)
        .await?;
    }
    Ok(pkg_id)
}

struct SeedSchedule {
    package_id: Option<Uuid>,
    delivery_mode: &'static str,
    classroom_id: Uuid,
    semester_id: Uuid,
    event_id: Uuid,
    activity_id: Option<Uuid>,
    starts_at: Timestamp,
    ends_at: Timestamp,
    actor_id: Uuid,
}

async fn insert_schedule_db(pool: &PgPool, s: &SeedSchedule) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, delivery_mode, classroom_id, semester_id, event_id, activity_id,
          starts_at, ends_at, duration_minutes, type, kind, status, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 90, 'FINAL', 'REGULAR', 'SCHEDULED', $10)",
    )
    .bind(id)
    .bind(s.package_id)
    .bind(s.delivery_mode)
    .bind(s.classroom_id)
    .bind(s.semester_id)
    .bind(s.event_id)
    .bind(s.activity_id)
    .bind(jiff_sqlx::Timestamp::from(s.starts_at))
    .bind(jiff_sqlx::Timestamp::from(s.ends_at))
    .bind(s.actor_id)
    .execute(pool)
    .await?;
    Ok(id)
}

struct SeedActivity {
    semester_id: Uuid,
    event_id: Uuid,
    grade_id: Uuid,
    subject_id: Uuid,
    delivery_mode: &'static str,
    offline_kind: Option<&'static str>,
    starts_at: Timestamp,
    ends_at: Timestamp,
    actor_id: Uuid,
}

async fn insert_activity_db(pool: &PgPool, a: &SeedActivity) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, event_id, grade_id, subject_id, type, policy, starts_at, ends_at,
          duration_minutes, delivery_mode, offline_kind, status, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'FINAL', '{}'::jsonb, $6, $7, 90, $8, $9, 'ACTIVE', $10)",
    )
    .bind(id)
    .bind(a.semester_id)
    .bind(a.event_id)
    .bind(a.grade_id)
    .bind(a.subject_id)
    .bind(jiff_sqlx::Timestamp::from(a.starts_at))
    .bind(jiff_sqlx::Timestamp::from(a.ends_at))
    .bind(a.delivery_mode)
    .bind(a.offline_kind)
    .bind(a.actor_id)
    .execute(pool)
    .await?;
    Ok(id)
}

struct SeedSession {
    schedule_id: Uuid,
    student_id: Uuid,
    room_id: Uuid,
    seat_number: i32,
    status: &'static str,
    started_at: Timestamp,
    deadline: Timestamp,
    submitted_at: Option<Timestamp>,
    synced: i32,
    unsynced: i32,
    last_seen_at: Option<Timestamp>,
    locked_by_violation: bool,
}

async fn insert_session_db(pool: &PgPool, s: &SeedSession) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at,
          status, submitted_at, room_id, seat_number, synced_answer_count, unsynced_count,
          last_seen_at, locked_by_violation, violation_count)
         VALUES ($1, $2, $3, $4, 'seed123', $5, $6, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
    )
    .bind(id)
    .bind(s.schedule_id)
    .bind(s.student_id)
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(s.started_at))
    .bind(jiff_sqlx::Timestamp::from(s.deadline))
    .bind(s.status)
    .bind((s.submitted_at).map(jiff_sqlx::Timestamp::from))
    .bind(s.room_id)
    .bind(s.seat_number)
    .bind(s.synced)
    .bind(s.unsynced)
    .bind((s.last_seen_at).map(jiff_sqlx::Timestamp::from))
    .bind(s.locked_by_violation)
    .bind(i32::from(s.locked_by_violation))
    .execute(pool)
    .await?;
    Ok(id)
}

const EXPECTED_EXAM_ROOMS_OPS: &[(&str, &str)] = &[
    ("GET", "/exam-events"),
    ("POST", "/exam-events"),
    ("GET", "/exam-events/{id}"),
    ("PATCH", "/exam-events/{id}"),
    ("GET", "/exam-events/{id}/attendance-files"),
    ("PUT", "/exam-events/{id}/attendance-files"),
    ("GET", "/exam-events/{id}/attendance-files/{fileId}"),
    ("POST", "/exam-events/{id}/credentials/reset"),
    ("GET", "/exam-events/{id}/print-pack"),
    ("GET", "/exam-events/{id}/rooms"),
    ("POST", "/exam-events/{id}/rooms"),
    ("POST", "/exam-events/{id}/seats/generate"),
    ("POST", "/exam-events/{id}/supervisor-slots/generate"),
    ("POST", "/exam-participant-numbers/issue"),
    ("POST", "/exam-participant-numbers/lookup"),
    ("GET", "/exam-rooms/field-notes"),
    ("GET", "/exam-rooms/overview"),
    ("GET", "/exam-rooms/reports"),
    ("PATCH", "/exam-rooms/{roomId}"),
    ("GET", "/exam-rooms/{roomId}/access-code"),
    ("GET", "/exam-rooms/{roomId}/audit-logs"),
    ("POST", "/exam-rooms/{roomId}/extend-time"),
    ("GET", "/exam-rooms/{roomId}/monitor"),
    ("GET", "/exam-rooms/{roomId}/reports/{slotId}"),
    ("PUT", "/exam-rooms/{roomId}/reports/{slotId}"),
    ("POST", "/exam-rooms/{roomId}/reports/{slotId}/absences"),
    ("POST", "/exam-rooms/{roomId}/reports/{slotId}/field-notes"),
    ("GET", "/exam-rooms/{roomId}/reports/{slotId}/file"),
    ("PUT", "/exam-rooms/{roomId}/reports/{slotId}/file"),
    ("POST", "/exam-rooms/{roomId}/reports/{slotId}/submit"),
    ("POST", "/exam-rooms/{roomId}/reports/{slotId}/verify"),
    ("POST", "/exam-rooms/{roomId}/rotate-token"),
    ("GET", "/exam-rooms/{roomId}/seats"),
    ("POST", "/exam-rooms/{roomId}/seats"),
    ("POST", "/exam-rooms/{roomId}/seats/{studentId}/allow-late"),
    ("GET", "/exam-rooms/{roomId}/supervisors"),
    ("POST", "/exam-rooms/{roomId}/supervisors"),
    (
        "POST",
        "/exam-rooms/{roomId}/supervisors/{slotId}/substitute",
    ),
];

#[test]
fn exam_rooms_openapi_contains_all_38_operations() -> TestResult {
    let doc = ExamRoomsApi::openapi();
    let val = serde_json::to_value(&doc)?;
    let paths = val["paths"]
        .as_object()
        .ok_or("openapi paths must be object")?;
    let mut ops: BTreeSet<(String, String)> = BTreeSet::new();
    for (p, methods) in paths {
        let map = methods.as_object().ok_or("path item must be object")?;
        for m in map.keys() {
            ops.insert((m.to_uppercase(), p.clone()));
        }
    }
    let expected: BTreeSet<(String, String)> = EXPECTED_EXAM_ROOMS_OPS
        .iter()
        .map(|(m, p)| ((*m).to_owned(), (*p).to_owned()))
        .collect();
    assert_eq!(ops.len(), 38);
    assert_eq!(ops, expected);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn overview_field_notes_and_reports_list_respect_visibility_and_filters(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let storage = Arc::new(RecordingStorage::default());
    let _audits = mount_audit_recorder(&mock).await;

    let coord_id = Uuid::new_v4();
    let reader_id = Uuid::new_v4();
    let tech_id = Uuid::new_v4();
    let sup_id = Uuid::new_v4();
    let other_sup_id = Uuid::new_v4();
    mount_identity(&mock, "tok-coord", coord_id, &["exam-rooms.manage-all"]).await;
    mount_identity(&mock, "tok-read", reader_id, &["exam-rooms.read-all"]).await;
    mount_identity(&mock, "tok-tech", tech_id, &["exam-rooms.technician"]).await;
    mount_identity(&mock, "tok-sup", sup_id, &["exam-rooms.supervise"]).await;
    mount_identity(&mock, "tok-none", Uuid::new_v4(), &["exam-rooms.supervise"]).await;

    let sem_id = Uuid::new_v4();
    let now = Timestamp::now();
    let event_id = insert_event_db(
        &pool,
        sem_id,
        "ACTIVE",
        now - SignedDuration::from_hours(24),
        now + SignedDuration::from_hours(120),
        coord_id,
    )
    .await?;
    let r1 = insert_room_db(&pool, event_id, "R01", "Ruang 01", 20, Some(tech_id)).await?;
    let _r2 = insert_room_db(&pool, event_id, "R02", "Ruang 02", 20, None).await?;
    let slot_now = insert_slot_db(
        &pool,
        r1,
        now - SignedDuration::from_mins(30),
        now + SignedDuration::from_mins(90),
        Some(sup_id),
        Some(sup_id),
    )
    .await?;
    let slot_foreign = insert_slot_db(
        &pool,
        r1,
        now + SignedDuration::from_hours(2),
        now + SignedDuration::from_hours(4),
        Some(other_sup_id),
        Some(other_sup_id),
    )
    .await?;

    let grade7 = Uuid::new_v4();
    let cls7a = Uuid::new_v4();
    let subj_math = Uuid::new_v4();
    let subj_ipa = Uuid::new_v4();
    let st1 = Uuid::new_v4();
    let st1_user = Uuid::new_v4();
    insert_seat_db(&pool, r1, event_id, st1, cls7a, 1).await?;

    let pkg_math =
        insert_package_with_questions(&pool, "UAS Math", subj_math, grade7, coord_id, 5).await?;
    let _sched = insert_schedule_db(
        &pool,
        &SeedSchedule {
            package_id: Some(pkg_math),
            delivery_mode: "ONLINE",
            classroom_id: cls7a,
            semester_id: sem_id,
            event_id,
            activity_id: None,
            starts_at: now - SignedDuration::from_mins(15),
            ends_at: now + SignedDuration::from_mins(75),
            actor_id: coord_id,
        },
    )
    .await?;
    let _act_ipa = insert_activity_db(
        &pool,
        &SeedActivity {
            semester_id: sem_id,
            event_id,
            grade_id: grade7,
            subject_id: subj_ipa,
            delivery_mode: "ONLINE",
            offline_kind: None,
            starts_at: now + SignedDuration::from_hours(2),
            ends_at: now + SignedDuration::from_hours(4),
            actor_id: coord_id,
        },
    )
    .await?;

    mount_directory_mocks(
        &mock,
        &[(st1, st1_user, "1001", "Ahmad Siswa")],
        &[(tech_id, "Teknisi Ali"), (sup_id, "Ustadz Ahmad")],
        &[(cls7a, grade7, "VII A")],
        &[(subj_math, "Matematika"), (subj_ipa, "IPA")],
        &[(st1, "2026-001")],
    )
    .await;

    let app = make_app(make_state(pool.clone(), &mock.uri(), storage)?);

    let (st, body) = req_json(
        &app,
        Method::GET,
        "/exam-rooms/overview",
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "overview body: {body}");
    assert_eq!(body["data"].as_array().map(Vec::len), Some(2));
    assert_eq!(body["data"][0]["code"], "R01");
    assert_eq!(body["data"][0]["registeredCount"], 1);
    assert_eq!(body["data"][0]["technicianName"], "Teknisi Ali");
    assert_eq!(body["data"][0]["currentSupervisorName"], "Ustadz Ahmad");
    assert_eq!(body["data"][0]["isSubstituted"], false);
    assert_eq!(body["data"][0]["isActiveNow"], true);

    let (st, read_ov) = req_json(
        &app,
        Method::GET,
        "/exam-rooms/overview",
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(read_ov["data"].as_array().map(Vec::len), Some(2));

    let (st, tech_ov) = req_json(
        &app,
        Method::GET,
        "/exam-rooms/overview",
        Some("tok-tech"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(tech_ov["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(tech_ov["data"][0]["code"], "R01");

    let (st, none_ov) = req_json(
        &app,
        Method::GET,
        "/exam-rooms/overview",
        Some("tok-none"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(none_ov["data"].as_array().map(Vec::len), Some(0));

    let (st, fn_res) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/reports/{slot_now}/field-notes"),
        Some("tok-sup"),
        Some(json!({
            "studentId": st1,
            "category": "OTHER",
            "note": "Keluar ruangan sebentar"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "field note create: {fn_res}");

    let (st, notes_now) = req_json(
        &app,
        Method::GET,
        "/exam-rooms/field-notes",
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "field notes: {notes_now}");
    assert_eq!(notes_now["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(notes_now["data"][0]["roomName"], "Ruang 01");
    assert_eq!(notes_now["data"][0]["studentName"], "Ahmad Siswa");
    assert_eq!(notes_now["data"][0]["slotId"], slot_now.to_string());

    let (st, notes_other) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/field-notes?slotIds={slot_foreign}"),
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(notes_other["data"].as_array().map(Vec::len), Some(0));

    let (st, all_reports) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/reports?eventId={event_id}"),
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "reports list: {all_reports}");
    assert_eq!(all_reports["data"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        all_reports["data"][0]["subjectNames"],
        json!(["Matematika"])
    );
    assert_eq!(all_reports["data"][0]["supervisorName"], "Ustadz Ahmad");
    assert_eq!(all_reports["data"][0]["hasAttachment"], false);
    assert_eq!(all_reports["data"][1]["subjectNames"], json!(["IPA"]));

    let (st, sup_reports) = req_json(
        &app,
        Method::GET,
        "/exam-rooms/reports",
        Some("tok-sup"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sup_reports["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(sup_reports["data"][0]["slotId"], slot_now.to_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn room_monitor_paginates_filters_summarises_and_scopes_access(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let storage = Arc::new(RecordingStorage::default());
    let _audits = mount_audit_recorder(&mock).await;

    let coord_id = Uuid::new_v4();
    let sup_id = Uuid::new_v4();
    let other_sup_id = Uuid::new_v4();
    mount_identity(&mock, "tok-coord", coord_id, &["exam-rooms.manage-all"]).await;
    mount_identity(&mock, "tok-sup", sup_id, &["exam-rooms.supervise"]).await;

    let sem_id = Uuid::new_v4();
    let now = Timestamp::now();
    let event_id = insert_event_db(
        &pool,
        sem_id,
        "ACTIVE",
        now - SignedDuration::from_hours(24),
        now + SignedDuration::from_hours(72),
        coord_id,
    )
    .await?;
    let room_id = insert_room_db(&pool, event_id, "R01", "Ruang 01", 30, None).await?;
    let slot_now = insert_slot_db(
        &pool,
        room_id,
        now - SignedDuration::from_mins(30),
        now + SignedDuration::from_mins(90),
        Some(sup_id),
        Some(sup_id),
    )
    .await?;
    let slot_foreign = insert_slot_db(
        &pool,
        room_id,
        now + SignedDuration::from_hours(2),
        now + SignedDuration::from_hours(4),
        Some(other_sup_id),
        Some(other_sup_id),
    )
    .await?;

    let grade7 = Uuid::new_v4();
    let cls_online = Uuid::new_v4();
    let cls_offline = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let pkg_id =
        insert_package_with_questions(&pool, "UAS Fiqih", subj_id, grade7, coord_id, 10).await?;

    let sched_online = insert_schedule_db(
        &pool,
        &SeedSchedule {
            package_id: Some(pkg_id),
            delivery_mode: "ONLINE",
            classroom_id: cls_online,
            semester_id: sem_id,
            event_id,
            activity_id: None,
            starts_at: now - SignedDuration::from_mins(20),
            ends_at: now + SignedDuration::from_mins(70),
            actor_id: coord_id,
        },
    )
    .await?;
    let _sched_offline = insert_schedule_db(
        &pool,
        &SeedSchedule {
            package_id: None,
            delivery_mode: "OFFLINE",
            classroom_id: cls_offline,
            semester_id: sem_id,
            event_id,
            activity_id: None,
            starts_at: now - SignedDuration::from_mins(20),
            ends_at: now + SignedDuration::from_mins(70),
            actor_id: coord_id,
        },
    )
    .await?;

    let students_ids: Vec<(Uuid, Uuid)> =
        (0..6).map(|_| (Uuid::new_v4(), Uuid::new_v4())).collect();
    for (i, (sid, _)) in students_ids.iter().enumerate() {
        let cls = if i == 5 { cls_offline } else { cls_online };
        insert_seat_db(&pool, room_id, event_id, *sid, cls, i32::try_from(i + 1)?).await?;
    }

    let s_in_prog = insert_session_db(
        &pool,
        &SeedSession {
            schedule_id: sched_online,
            student_id: students_ids[0].0,
            room_id,
            seat_number: 1,
            status: "IN_PROGRESS",
            started_at: now - SignedDuration::from_mins(10),
            deadline: now + SignedDuration::from_mins(60),
            submitted_at: None,
            synced: 7,
            unsynced: 2,
            last_seen_at: Some(now),
            locked_by_violation: false,
        },
    )
    .await?;
    let _s_locked = insert_session_db(
        &pool,
        &SeedSession {
            schedule_id: sched_online,
            student_id: students_ids[1].0,
            room_id,
            seat_number: 2,
            status: "IN_PROGRESS",
            started_at: now - SignedDuration::from_mins(10),
            deadline: now + SignedDuration::from_mins(60),
            submitted_at: None,
            synced: 5,
            unsynced: 0,
            last_seen_at: Some(now),
            locked_by_violation: true,
        },
    )
    .await?;
    let _s_done = insert_session_db(
        &pool,
        &SeedSession {
            schedule_id: sched_online,
            student_id: students_ids[2].0,
            room_id,
            seat_number: 3,
            status: "SUBMITTED",
            started_at: now - SignedDuration::from_mins(15),
            deadline: now + SignedDuration::from_mins(60),
            submitted_at: Some(now - SignedDuration::from_mins(1)),
            synced: 10,
            unsynced: 0,
            last_seen_at: Some(now),
            locked_by_violation: false,
        },
    )
    .await?;

    sqlx::query(
        "INSERT INTO exam_session_events (session_id, client_id, type, is_violation, detail, occurred_at)
         VALUES ($1, 'ev-1', 'LEFT_APP', true, 'Keluar aplikasi', $2)",
    )
    .bind(s_in_prog)
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_secs(5)))
    .execute(&pool)
    .await?;

    let student_mocks: Vec<(Uuid, Uuid, &str, &str)> = vec![
        (students_ids[0].0, students_ids[0].1, "2001", "Zaid Pertama"),
        (students_ids[1].0, students_ids[1].1, "2002", "Budi Kedua"),
        (students_ids[2].0, students_ids[2].1, "2003", "Citra Ketiga"),
        (students_ids[3].0, students_ids[3].1, "2004", "Dina Keempat"),
        (students_ids[4].0, students_ids[4].1, "2005", "Eka Kelima"),
        (
            students_ids[5].0,
            students_ids[5].1,
            "2006",
            "Farah Offline",
        ),
    ];
    mount_directory_mocks(
        &mock,
        &student_mocks,
        &[(sup_id, "Ustadz Pengawas")],
        &[
            (cls_online, grade7, "VII A"),
            (cls_offline, grade7, "VII B"),
        ],
        &[(subj_id, "Fiqih")],
        &[(students_ids[0].0, "PES-001")],
    )
    .await;

    let app = make_app(make_state(pool.clone(), &mock.uri(), storage)?);

    let (st, abs_res) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{room_id}/reports/{slot_now}/absences"),
        Some("tok-sup"),
        Some(json!({
            "studentId": students_ids[3].0,
            "scheduleId": sched_online,
            "reason": "SICK",
            "note": "Demam"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "absence record: {abs_res}");

    let (st, page1) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{room_id}/monitor?page=1&limit=5"),
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "monitor body: {page1}");
    assert_eq!(page1["statusCode"], 200);
    assert_eq!(page1["data"].as_array().map(Vec::len), Some(5));
    assert_eq!(page1["data"][0]["seatNumber"], 1);
    assert_eq!(page1["data"][0]["participantNumber"], "PES-001");
    assert_eq!(page1["data"][0]["totalQuestions"], 10);
    assert_eq!(page1["data"][0]["session"]["answeredCount"], 9);
    assert_eq!(page1["data"][0]["session"]["lastEvent"]["type"], "LEFT_APP");
    assert_eq!(page1["data"][3]["absence"]["reason"], "SICK");
    assert_eq!(page1["meta"]["total"], 6);
    assert_eq!(page1["meta"]["room"]["eventId"], event_id.to_string());
    assert_eq!(page1["meta"]["summary"]["totalRegistered"], 6);
    assert_eq!(page1["meta"]["summary"]["notStartedCount"], 2);
    assert_eq!(page1["meta"]["summary"]["inProgressCount"], 2);
    assert_eq!(page1["meta"]["summary"]["offlineOrUnsyncedCount"], 1);
    assert_eq!(page1["meta"]["summary"]["lockedOrViolationCount"], 1);
    assert_eq!(page1["meta"]["summary"]["finishedCount"], 1);
    assert_eq!(page1["meta"]["summary"]["absentMarkedCount"], 1);
    assert!(page1["meta"]["token"]["accessCode"].is_string());
    assert!(page1["meta"]["window"]["startsAt"].is_string());

    let (st, locked_only) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{room_id}/monitor?status=LOCKED"),
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(locked_only["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(locked_only["data"][0]["studentName"], "Budi Kedua");
    assert_eq!(locked_only["meta"]["summary"]["totalRegistered"], 6);

    let (st, page2) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{room_id}/monitor?page=2&limit=5"),
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(page2["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(page2["data"][0]["offline"], true);

    let (st, forbidden_slot) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{room_id}/monitor?slotId={slot_foreign}"),
        Some("tok-sup"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(forbidden_slot["code"], "ROOM_FORBIDDEN");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_report_lifecycle_draft_submit_replace_download_verify_reopen(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let storage = Arc::new(RecordingStorage::default());
    let audits = mount_audit_recorder(&mock).await;

    let coord_id = Uuid::new_v4();
    let sup_id = Uuid::new_v4();
    mount_identity(&mock, "tok-coord", coord_id, &["exam-rooms.manage-all"]).await;
    mount_identity(&mock, "tok-sup", sup_id, &["exam-rooms.supervise"]).await;

    let sem_id = Uuid::new_v4();
    let now = Timestamp::now();
    let event_id = insert_event_db(
        &pool,
        sem_id,
        "ACTIVE",
        now - SignedDuration::from_hours(24),
        now + SignedDuration::from_hours(72),
        coord_id,
    )
    .await?;
    let room_id = insert_room_db(&pool, event_id, "R-01", "Ruang 01", 20, None).await?;
    let slot_id = insert_slot_db(
        &pool,
        room_id,
        now - SignedDuration::from_mins(30),
        now + SignedDuration::from_mins(90),
        Some(sup_id),
        Some(sup_id),
    )
    .await?;
    let grade7 = Uuid::new_v4();
    let cls7a = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let st_seated = Uuid::new_v4();
    let st_started = Uuid::new_v4();
    insert_seat_db(&pool, room_id, event_id, st_seated, cls7a, 1).await?;
    insert_seat_db(&pool, room_id, event_id, st_started, cls7a, 2).await?;

    let pkg_id =
        insert_package_with_questions(&pool, "UAS Arab", subj_id, grade7, coord_id, 5).await?;
    let sched_id = insert_schedule_db(
        &pool,
        &SeedSchedule {
            package_id: Some(pkg_id),
            delivery_mode: "ONLINE",
            classroom_id: cls7a,
            semester_id: sem_id,
            event_id,
            activity_id: None,
            starts_at: now - SignedDuration::from_mins(10),
            ends_at: now + SignedDuration::from_mins(60),
            actor_id: coord_id,
        },
    )
    .await?;
    let _spanning_sched = insert_schedule_db(
        &pool,
        &SeedSchedule {
            package_id: Some(pkg_id),
            delivery_mode: "ONLINE",
            classroom_id: cls7a,
            semester_id: sem_id,
            event_id,
            activity_id: None,
            starts_at: now - SignedDuration::from_hours(2),
            ends_at: now + SignedDuration::from_mins(15),
            actor_id: coord_id,
        },
    )
    .await?;
    sqlx::query(
        "INSERT INTO exam_session_audit_logs (room_id, action, actor_id, reason, created_at)
         VALUES ($1, 'ROTATE_ROOM_TOKEN', $2, 'outside window', $3),
                ($1, 'ROTATE_ROOM_TOKEN', $2, 'inside window', $4)",
    )
    .bind(room_id)
    .bind(sup_id)
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_hours(3),
    ))
    .bind(jiff_sqlx::Timestamp::from(
        now - SignedDuration::from_mins(2),
    ))
    .execute(&pool)
    .await?;
    let _started = insert_session_db(
        &pool,
        &SeedSession {
            schedule_id: sched_id,
            student_id: st_started,
            room_id,
            seat_number: 2,
            status: "IN_PROGRESS",
            started_at: now - SignedDuration::from_mins(5),
            deadline: now + SignedDuration::from_mins(60),
            submitted_at: None,
            synced: 2,
            unsynced: 0,
            last_seen_at: Some(now),
            locked_by_violation: false,
        },
    )
    .await?;

    mount_directory_mocks(
        &mock,
        &[
            (st_seated, Uuid::new_v4(), "3001", "Siswa Absen"),
            (st_started, Uuid::new_v4(), "3002", "Siswa Aktif"),
        ],
        &[(sup_id, "Ustadz")],
        &[(cls7a, grade7, "VII A")],
        &[(subj_id, "Bahasa Arab")],
        &[],
    )
    .await;

    let app = make_app(make_state(
        pool.clone(),
        &mock.uri(),
        Arc::clone(&storage) as Arc<dyn ObjectStoragePort>,
    )?);

    let base = format!("/exam-rooms/{room_id}/reports/{slot_id}");

    let (st, report) = req_json(&app, Method::GET, &base, Some("tok-sup"), None).await?;
    assert_eq!(st, StatusCode::OK, "get report: {report}");
    assert_eq!(report["data"]["status"], "DRAFT");
    assert_eq!(report["data"]["hasAttachment"], false);
    assert_eq!(
        report["data"]["schedules"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        report["data"]["auditLogs"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(report["data"]["auditLogs"][0]["reason"], "inside window");

    let (st, saved) = req_json(
        &app,
        Method::PUT,
        &base,
        Some("tok-sup"),
        Some(json!({ "condition": "TECHNICAL_ISSUE", "incidentNotes": "Lampu berkedip" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "save draft: {saved}");
    assert_eq!(saved["data"]["condition"], "TECHNICAL_ISSUE");
    assert_eq!(saved["data"]["incidentNotes"], "Lampu berkedip");

    let (st, already_started) = req_json(
        &app,
        Method::POST,
        &format!("{base}/absences"),
        Some("tok-sup"),
        Some(json!({ "studentId": st_started, "scheduleId": sched_id, "reason": "ABSENT" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(already_started["code"], "SESSION_ALREADY_STARTED");

    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!("{base}/absences"),
        Some("tok-sup"),
        Some(json!({
            "studentId": st_seated,
            "scheduleId": sched_id,
            "reason": "PERMITTED",
            "note": "Lomba"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _, _) = req_bytes(
        &app,
        Method::GET,
        &format!("{base}/file"),
        Some("tok-sup"),
        None,
        Vec::new(),
    )
    .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);

    let mut oversized_pdf = vec![b'0'; 10 * 1024 * 1024 + 1];
    oversized_pdf[..PDF_BYTES.len()].copy_from_slice(PDF_BYTES);
    let (st, too_large) = req_multipart(
        &app,
        Method::POST,
        &format!("{base}/submit"),
        "tok-sup",
        &[("file", Some("huge.pdf"), &oversized_pdf)],
    )
    .await?;
    assert_eq!(
        st,
        StatusCode::PAYLOAD_TOO_LARGE,
        "oversized submit: {too_large}"
    );
    assert_eq!(storage.keys().await, Vec::<String>::new());

    let (st, bad_magic) = req_multipart(
        &app,
        Method::POST,
        &format!("{base}/submit"),
        "tok-sup",
        &[("file", Some("evil.pdf"), b"not a real pdf")],
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "bad magic: {bad_magic}");
    assert_eq!(storage.keys().await, Vec::<String>::new());

    let (st, submitted) = req_multipart(
        &app,
        Method::POST,
        &format!("{base}/submit"),
        "tok-sup",
        &[("file", Some("ba-signed.pdf"), PDF_BYTES)],
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "submit: {submitted}");
    assert_eq!(submitted["data"]["status"], "SUBMITTED");
    assert_eq!(submitted["data"]["hasAttachment"], true);
    assert_eq!(submitted["data"]["attachmentName"], "ba-signed.pdf");
    let first_keys = storage.keys().await;
    assert_eq!(first_keys.len(), 1);
    assert!(first_keys[0].starts_with("exam/room-reports/"));

    let (st, locked) = req_json(
        &app,
        Method::PUT,
        &base,
        Some("tok-sup"),
        Some(json!({ "incidentNotes": "telat" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(locked["code"], "REPORT_LOCKED");

    let (st, dl_headers, dl_bytes) = req_bytes(
        &app,
        Method::GET,
        &format!("{base}/file"),
        Some("tok-sup"),
        None,
        Vec::new(),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dl_bytes, PDF_BYTES);
    assert_eq!(
        dl_headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    assert_eq!(
        dl_headers
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        dl_headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    let disp = dl_headers
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        disp.starts_with("attachment; filename=\"berita-acara-R-01-") && disp.ends_with(".pdf\"")
    );

    let (st, sup_replace) = req_multipart(
        &app,
        Method::PUT,
        &format!("{base}/file"),
        "tok-sup",
        &[("file", Some("new.jpg"), JPG_BYTES)],
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(sup_replace["code"], "REPORT_FILE_FORBIDDEN");

    let (st, replaced) = req_multipart(
        &app,
        Method::PUT,
        &format!("{base}/file"),
        "tok-coord",
        &[("file", Some("scan-clear.jpg"), JPG_BYTES)],
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "replace file: {replaced}");
    assert_eq!(replaced["data"]["attachmentName"], "scan-clear.jpg");
    let second_keys = storage.keys().await;
    assert_eq!(second_keys.len(), 1);
    assert_ne!(second_keys[0], first_keys[0]);
    assert!(storage.deleted_keys().await.contains(&first_keys[0]));

    let (st, sup_verify) = req_json(
        &app,
        Method::POST,
        &format!("{base}/verify"),
        Some("tok-sup"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(sup_verify["code"], "REPORT_VERIFY_FORBIDDEN");

    let (st, verified) = req_json(
        &app,
        Method::POST,
        &format!("{base}/verify"),
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "verify: {verified}");
    assert_eq!(verified["data"]["status"], "VERIFIED");

    let (st, post_verify_replace) = req_multipart(
        &app,
        Method::PUT,
        &format!("{base}/file"),
        "tok-coord",
        &[("file", Some("late.png"), PNG_BYTES)],
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(post_verify_replace["code"], "REPORT_VERIFIED");
    assert_eq!(storage.keys().await, second_keys);

    let (st, sup_reopen) = req_json(
        &app,
        Method::PUT,
        &base,
        Some("tok-sup"),
        Some(json!({ "reopen": true })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(sup_reopen["code"], "REPORT_LOCKED");

    let (st, reopened) = req_json(
        &app,
        Method::PUT,
        &base,
        Some("tok-coord"),
        Some(json!({ "reopen": true, "incidentNotes": "Revisi koordinator" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "reopen: {reopened}");
    assert_eq!(reopened["data"]["status"], "DRAFT");
    assert_eq!(reopened["data"]["incidentNotes"], "Revisi koordinator");

    let (st, resubmitted) = req_multipart(
        &app,
        Method::POST,
        &format!("{base}/submit"),
        "tok-sup",
        &[("file", Some("ba-v2.png"), PNG_BYTES)],
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "resubmit: {resubmitted}");
    assert_eq!(storage.keys().await.len(), 1);
    assert!(storage.deleted_keys().await.contains(&second_keys[0]));

    let mirrored = audits.lock().await;
    let actions: Vec<&str> = mirrored
        .iter()
        .filter_map(|e| e["action"].as_str())
        .collect();
    assert!(actions.contains(&"exam-rooms.submit-report"));
    assert!(actions.contains(&"exam-rooms.replace-report-file"));
    assert!(actions.contains(&"exam-rooms.verify-report"));
    assert!(actions.contains(&"exam-rooms.reopen-report"));
    for entry in mirrored.iter() {
        assert!(!entry.to_string().contains("%PDF"));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_and_replace_races_delete_orphan_s3_objects(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let storage = Arc::new(RecordingStorage::default());
    let _audits = mount_audit_recorder(&mock).await;

    let coord_id = Uuid::new_v4();
    let sup_id = Uuid::new_v4();
    mount_identity(&mock, "tok-coord", coord_id, &["exam-rooms.manage-all"]).await;
    mount_identity(&mock, "tok-sup", sup_id, &["exam-rooms.supervise"]).await;
    mount_directory_mocks(&mock, &[], &[], &[], &[], &[]).await;

    let sem_id = Uuid::new_v4();
    let now = Timestamp::now();
    let event_id = insert_event_db(
        &pool,
        sem_id,
        "ACTIVE",
        now - SignedDuration::from_hours(24),
        now + SignedDuration::from_hours(72),
        coord_id,
    )
    .await?;
    let room_id = insert_room_db(&pool, event_id, "R01", "Ruang 01", 20, None).await?;
    let slot_id = insert_slot_db(
        &pool,
        room_id,
        now - SignedDuration::from_mins(30),
        now + SignedDuration::from_mins(90),
        Some(sup_id),
        Some(sup_id),
    )
    .await?;

    let app = make_app(make_state(
        pool.clone(),
        &mock.uri(),
        Arc::clone(&storage) as Arc<dyn ObjectStoragePort>,
    )?);
    let base = format!("/exam-rooms/{room_id}/reports/{slot_id}");

    *storage.put_barrier.lock().await = Some(Arc::new(Barrier::new(2)));
    let app_a = app.clone();
    let app_b = app.clone();
    let submit_uri = format!("{base}/submit");
    let uri_a = submit_uri.clone();
    let uri_b = submit_uri;
    let (res_a, res_b) = tokio::join!(
        req_multipart(
            &app_a,
            Method::POST,
            &uri_a,
            "tok-sup",
            &[("file", Some("a.pdf"), PDF_BYTES)]
        ),
        req_multipart(
            &app_b,
            Method::POST,
            &uri_b,
            "tok-sup",
            &[("file", Some("b.pdf"), PDF_BYTES)]
        ),
    );
    *storage.put_barrier.lock().await = None;

    let (st_a, body_a) = res_a?;
    let (st_b, body_b) = res_b?;
    let statuses = [st_a, st_b];
    assert!(
        statuses.contains(&StatusCode::CREATED),
        "a={st_a} {body_a}, b={st_b} {body_b}"
    );
    assert!(
        statuses.contains(&StatusCode::CONFLICT),
        "a={st_a} {body_a}, b={st_b} {body_b}"
    );
    let loser_body = if st_a == StatusCode::CONFLICT {
        &body_a
    } else {
        &body_b
    };
    assert_eq!(loser_body["code"], "REPORT_LOCKED");
    assert_eq!(storage.keys().await.len(), 1);
    assert_eq!(storage.deleted_keys().await.len(), 1);

    let winning_key = storage.keys().await[0].clone();
    let put_started = Arc::new(Notify::new());
    let release_put = Arc::new(Notify::new());
    *storage.on_put_notify.lock().await = Some(Arc::clone(&put_started));
    *storage.release_put.lock().await = Some(Arc::clone(&release_put));

    let app_replace = app.clone();
    let replace_uri = format!("{base}/file");
    let replace_task = tokio::spawn(async move {
        req_multipart(
            &app_replace,
            Method::PUT,
            &replace_uri,
            "tok-coord",
            &[("file", Some("raced.jpg"), JPG_BYTES)],
        )
        .await
        .map_err(|e| e.to_string())
    });

    put_started.notified().await;
    let (verify_st, verify_body) = req_json(
        &app,
        Method::POST,
        &format!("{base}/verify"),
        Some("tok-coord"),
        None,
    )
    .await?;
    assert_eq!(
        verify_st,
        StatusCode::CREATED,
        "concurrent verify: {verify_body}"
    );
    release_put.notify_one();

    let (replace_st, replace_body) = replace_task.await??;
    assert_eq!(
        replace_st,
        StatusCode::CONFLICT,
        "raced replace: {replace_body}"
    );
    assert_eq!(replace_body["code"], "REPORT_VERIFIED");
    assert_eq!(storage.keys().await, vec![winning_key]);
    assert_eq!(storage.deleted_keys().await.len(), 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_files_wib_validation_upsert_download_and_s3_rollback(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let storage = Arc::new(RecordingStorage::default());
    let audits = mount_audit_recorder(&mock).await;

    let mgr_id = Uuid::new_v4();
    let reader_id = Uuid::new_v4();
    let outsider_id = Uuid::new_v4();
    mount_identity(&mock, "tok-mgr", mgr_id, &["exam-events.manage"]).await;
    mount_identity(&mock, "tok-read", reader_id, &["exam-events.read"]).await;
    mount_identity(&mock, "tok-out", outsider_id, &["exam-rooms.supervise"]).await;

    let sem_id = Uuid::new_v4();
    let slot_start =
        jiff::tz::TimeZone::UTC.to_timestamp(jiff::civil::date(2026, 11, 17).at(18, 30, 0, 0))?;
    let slot_end = slot_start + SignedDuration::from_hours(2);
    let event_id = insert_event_db(
        &pool,
        sem_id,
        "ACTIVE",
        slot_start - SignedDuration::from_hours(24),
        slot_end + SignedDuration::from_hours(120),
        mgr_id,
    )
    .await?;
    let room_id = insert_room_db(&pool, event_id, "R-01", "Ruang 01", 20, None).await?;
    let slot_id = insert_slot_db(
        &pool,
        room_id,
        slot_start,
        slot_end,
        Some(mgr_id),
        Some(mgr_id),
    )
    .await?;

    let app = make_app(make_state(
        pool.clone(),
        &mock.uri(),
        Arc::clone(&storage) as Arc<dyn ObjectStoragePort>,
    )?);
    let base = format!("/exam-events/{event_id}/attendance-files");

    let (st, _) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-read",
        &[
            ("kind", None, b"SUPERVISOR"),
            ("day", None, b"2026-11-18"),
            ("file", Some("s.pdf"), PDF_BYTES),
        ],
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, wrong_day) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-mgr",
        &[
            ("kind", None, b"STUDENT"),
            ("day", None, b"2026-11-17"),
            ("roomId", None, room_id.to_string().as_bytes()),
            ("slotId", None, slot_id.to_string().as_bytes()),
            ("file", Some("s.pdf"), PDF_BYTES),
        ],
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "wrong WIB day: {wrong_day}");
    assert_eq!(storage.keys().await, Vec::<String>::new());

    let (st, student_saved) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-mgr",
        &[
            ("kind", None, b"STUDENT"),
            ("day", None, b"2026-11-18"),
            ("roomId", None, room_id.to_string().as_bytes()),
            ("slotId", None, slot_id.to_string().as_bytes()),
            ("file", Some("daftar-siswa.pdf"), PDF_BYTES),
        ],
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "student upload: {student_saved}");
    assert_eq!(student_saved["data"]["kind"], "STUDENT");
    assert_eq!(student_saved["data"]["day"], "2026-11-18");
    let student_file_id = student_saved["data"]["id"].as_str().ok_or("file id")?;

    let (st, sup_saved) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-mgr",
        &[
            ("kind", None, b"SUPERVISOR"),
            ("day", None, b"2026-11-18"),
            ("file", Some("pengawas.pdf"), PDF_BYTES),
        ],
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "supervisor upload: {sup_saved}");
    assert!(sup_saved["data"]["roomId"].is_null());

    let (st, tech_first) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-mgr",
        &[
            ("kind", None, b"TECHNICIAN"),
            ("day", None, b"2026-11-18"),
            ("roomId", None, room_id.to_string().as_bytes()),
            ("file", Some("tech-v1.pdf"), PDF_BYTES),
        ],
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "tech first: {tech_first}");
    let tech_id_first = tech_first["data"]["id"]
        .as_str()
        .ok_or("tech id")?
        .to_owned();
    assert_eq!(storage.keys().await.len(), 3);

    let (st, tech_second) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-mgr",
        &[
            ("kind", None, b"TECHNICIAN"),
            ("day", None, b"2026-11-18"),
            ("roomId", None, room_id.to_string().as_bytes()),
            ("file", Some("tech-v2.png"), PNG_BYTES),
        ],
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "tech second: {tech_second}");
    assert_eq!(tech_second["data"]["id"], tech_id_first);
    assert_eq!(tech_second["data"]["originalName"], "tech-v2.png");
    assert_eq!(storage.keys().await.len(), 3);
    assert_eq!(storage.deleted_keys().await.len(), 1);

    *storage.fail_delete.lock().await = true;
    let (st, tech_third) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-mgr",
        &[
            ("kind", None, b"TECHNICIAN"),
            ("day", None, b"2026-11-18"),
            ("roomId", None, room_id.to_string().as_bytes()),
            ("file", Some("tech-v3.jpg"), JPG_BYTES),
        ],
    )
    .await?;
    *storage.fail_delete.lock().await = false;
    assert_eq!(st, StatusCode::OK, "delete-tolerant replace: {tech_third}");
    assert_eq!(tech_third["data"]["id"], tech_id_first);
    assert_eq!(tech_third["data"]["originalName"], "tech-v3.jpg");
    assert_eq!(storage.deleted_keys().await.len(), 2);

    let (st, listed) = req_json(
        &app,
        Method::GET,
        &format!("{base}?kind=TECHNICIAN&day=2026-11-18"),
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(listed["data"].as_array().map(Vec::len), Some(1));

    let (st, dl_headers, dl_bytes) = req_bytes(
        &app,
        Method::GET,
        &format!("{base}/{student_file_id}"),
        Some("tok-read"),
        None,
        Vec::new(),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dl_bytes, PDF_BYTES);
    assert_eq!(
        dl_headers
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        dl_headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    let disp = dl_headers
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        disp.starts_with("attachment; filename=\"daftar-hadir-peserta-R-01-")
            && disp.ends_with(".pdf\"")
    );

    let (st, _) = req_json(&app, Method::GET, &base, Some("tok-out"), None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let keys_before_fail = storage.keys().await;
    sqlx::query(
        "CREATE OR REPLACE FUNCTION fail_attendance_upsert() RETURNS trigger AS $$
         BEGIN RAISE EXCEPTION 'simulated db failure'; END;
         $$ LANGUAGE plpgsql;",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "CREATE TRIGGER trg_fail_attendance
         BEFORE INSERT OR UPDATE ON exam_attendance_files
         FOR EACH ROW EXECUTE FUNCTION fail_attendance_upsert();",
    )
    .execute(&pool)
    .await?;

    let (st, _) = req_multipart(
        &app,
        Method::PUT,
        &base,
        "tok-mgr",
        &[
            ("kind", None, b"TECHNICIAN"),
            ("day", None, b"2026-11-19"),
            ("roomId", None, room_id.to_string().as_bytes()),
            ("file", Some("rollback.pdf"), PDF_BYTES),
        ],
    )
    .await?;
    assert_eq!(st, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(storage.keys().await, keys_before_fail);
    assert_eq!(storage.deleted_keys().await.len(), 3);

    let mirrored = audits.lock().await;
    assert!(
        mirrored
            .iter()
            .any(|e| e["action"] == "exam-rooms.upload-attendance-file")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cross_module_list_absences_by_schedule_student_exports(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let storage = Arc::new(RecordingStorage::default());
    let _audits = mount_audit_recorder(&mock).await;

    let sup_id = Uuid::new_v4();
    mount_identity(&mock, "tok-sup", sup_id, &["exam-rooms.supervise"]).await;

    let sem_id = Uuid::new_v4();
    let now = Timestamp::now();
    let event_id = insert_event_db(
        &pool,
        sem_id,
        "ACTIVE",
        now - SignedDuration::from_hours(24),
        now + SignedDuration::from_hours(48),
        sup_id,
    )
    .await?;
    let room_id = insert_room_db(&pool, event_id, "R01", "Ruang 01", 20, None).await?;
    let slot_id = insert_slot_db(
        &pool,
        room_id,
        now - SignedDuration::from_mins(30),
        now + SignedDuration::from_mins(90),
        Some(sup_id),
        Some(sup_id),
    )
    .await?;
    let cls_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let s1 = Uuid::new_v4();
    let s2 = Uuid::new_v4();
    insert_seat_db(&pool, room_id, event_id, s1, cls_id, 1).await?;
    insert_seat_db(&pool, room_id, event_id, s2, cls_id, 2).await?;
    let sched_id = insert_schedule_db(
        &pool,
        &SeedSchedule {
            package_id: None,
            delivery_mode: "OFFLINE",
            classroom_id: cls_id,
            semester_id: sem_id,
            event_id,
            activity_id: None,
            starts_at: now - SignedDuration::from_mins(10),
            ends_at: now + SignedDuration::from_mins(60),
            actor_id: sup_id,
        },
    )
    .await?;

    mount_directory_mocks(
        &mock,
        &[
            (s1, Uuid::new_v4(), "4001", "Satu"),
            (s2, Uuid::new_v4(), "4002", "Dua"),
        ],
        &[],
        &[(cls_id, grade_id, "VII A")],
        &[(subj_id, "Praktek")],
        &[],
    )
    .await;

    let app = make_app(make_state(pool.clone(), &mock.uri(), storage)?);
    let url = format!("/exam-rooms/{room_id}/reports/{slot_id}/absences");

    let (st1, _) = req_json(
        &app,
        Method::POST,
        &url,
        Some("tok-sup"),
        Some(json!({ "studentId": s1, "scheduleId": sched_id, "reason": "SICK", "note": "Flu" })),
    )
    .await?;
    assert_eq!(st1, StatusCode::CREATED);
    let (st2, _) = req_json(
        &app,
        Method::POST,
        &url,
        Some("tok-sup"),
        Some(json!({ "studentId": s2, "scheduleId": sched_id, "reason": "ABSENT" })),
    )
    .await?;
    assert_eq!(st2, StatusCode::CREATED);

    let single = list_absences_by_schedule_student(&pool, sched_id, s1).await?;
    assert_eq!(single.len(), 1);
    assert_eq!(single[0].student_id, s1);
    assert_eq!(single[0].schedule_id, sched_id);
    assert_eq!(single[0].reason, MakeupReason::Sick);
    assert_eq!(single[0].note.as_deref(), Some("Flu"));

    let batch = list_absences_by_schedule_students(&pool, sched_id, &[s1, s2]).await?;
    assert_eq!(batch.len(), 2);
    assert_eq!(batch[0].student_id, s1);
    assert_eq!(batch[1].student_id, s2);
    Ok(())
}
