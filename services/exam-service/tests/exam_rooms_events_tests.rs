use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_rooms::{
    ExamRoomsApi, NewExamSessionAuditLog, RoomAccessService, SessionAuditAction, bulk_router,
    events_router, find_room_by_id, find_seat, participant_numbers_router, room_scope,
    rooms_router, write_session_audit_log,
};
use exam_service::shared::access_code::derive_access_code;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use service_kit::audit_log::HttpAuditLogClient;
use service_kit::auth::AuthenticatedUser;
use service_kit::cache::TtlCache;
use service_kit::error::{AppError, Refusal};
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig};
use service_kit::service_client::ServiceClient;
use service_kit::storage::{ObjectStoragePort, StoredObject};
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use tokio::sync::Semaphore;
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, Request as WiremockRequest, Respond, ResponseTemplate};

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

fn make_state(pool: PgPool, mock_uri: &str) -> Result<ExamState, reqwest::Error> {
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
        storage: Arc::new(NoopStorage),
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
    events_router()
        .merge(rooms_router())
        .merge(bulk_router())
        .merge(participant_numbers_router())
        .with_state(state)
}

async fn req_raw(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, HeaderMap, Value), Box<dyn std::error::Error>> {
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
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    Ok((status, headers, parsed))
}

async fn req_json(
    app: &Router,
    method_val: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (status, _, parsed) = req_raw(app, method_val, uri, token, body).await?;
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

async fn mount_audit_ok(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": null })))
        .mount(server)
        .await;
}

fn auth_user(id: Uuid, perms: &[&str]) -> AuthenticatedUser {
    AuthenticatedUser {
        user_id: id.to_string(),
        username: "u".to_owned(),
        session_id: "s".to_owned(),
        roles: Vec::new(),
        permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
    }
}

async fn seed_event(
    app: &Router,
    token: &str,
    semester_id: Uuid,
    name: &str,
    exam_type: &str,
    starts: Timestamp,
    ends: Timestamp,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (status, body) = req_json(
        app,
        Method::POST,
        "/exam-events",
        Some(token),
        Some(json!({
            "semesterId": semester_id,
            "name": name,
            "type": exam_type,
            "startsAt": starts,
            "endsAt": ends
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "seed_event body: {body}");
    let id_str = body["data"]["id"]
        .as_str()
        .ok_or("missing event id in response")?;
    Ok(Uuid::parse_str(id_str)?)
}

async fn seed_room(
    app: &Router,
    token: &str,
    event_id: Uuid,
    code: &str,
    capacity: i32,
    tech: Option<Uuid>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let mut payload = json!({
        "code": code,
        "name": format!("Ruang {code}"),
        "building": "Gedung A",
        "capacity": capacity
    });
    if let Some(uid) = tech {
        payload["technicianUserId"] = json!(uid);
    }
    let (status, body) = req_json(
        app,
        Method::POST,
        &format!("/exam-events/{event_id}/rooms"),
        Some(token),
        Some(payload),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "seed_room body: {body}");
    let id_str = body["data"]["id"]
        .as_str()
        .ok_or("missing room id in response")?;
    Ok(Uuid::parse_str(id_str)?)
}

struct SeedSessionParams {
    semester_id: Uuid,
    event_id: Uuid,
    room_id: Uuid,
    student_id: Uuid,
    user_id: Uuid,
    seat_number: i32,
    schedule_ends: Timestamp,
    deadline: Timestamp,
}

async fn seed_schedule_and_session(
    pool: &PgPool,
    params: SeedSessionParams,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let classroom_id = Uuid::new_v4();
    let actor = Uuid::new_v4();
    let pkg_id = Uuid::new_v4();
    let sched_id = Uuid::new_v4();
    let sess_id = Uuid::new_v4();
    let starts = params.schedule_ends - SignedDuration::from_hours(2);
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, 'Pkg', $2, $3, 'LOCKED', $4)",
    )
    .bind(pkg_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(actor)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules
         (id, package_id, classroom_id, semester_id, event_id, starts_at, ends_at, duration_minutes, type, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 90, 'MIDTERM', $8)",
    )
    .bind(sched_id)
    .bind(pkg_id)
    .bind(classroom_id)
    .bind(params.semester_id)
    .bind(params.event_id)
    .bind(jiff_sqlx::Timestamp::from(starts))
    .bind(jiff_sqlx::Timestamp::from(params.schedule_ends))
    .bind(actor)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO exam_sessions
         (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at, deadline, finalize_at, room_id, seat_number)
         VALUES ($1, $2, $3, $4, 'dev-1', 'seed-1', $5, $6, $7, $8, $9)",
    )
    .bind(sess_id)
    .bind(sched_id)
    .bind(params.student_id)
    .bind(params.user_id)
    .bind(jiff_sqlx::Timestamp::from(starts))
    .bind(jiff_sqlx::Timestamp::from(params.deadline))
    .bind(jiff_sqlx::Timestamp::from(params.deadline + SignedDuration::from_mins(10)))
    .bind(params.room_id)
    .bind(params.seat_number)
    .execute(pool)
    .await?;
    Ok((sched_id, sess_id))
}

const EXPECTED_PART1_ROUTES: &[(&str, &[&str])] = &[
    ("/exam-events", &["get", "post"]),
    ("/exam-events/{id}", &["get", "patch"]),
    ("/exam-events/{id}/rooms", &["get", "post"]),
    ("/exam-events/{id}/print-pack", &["get"]),
    ("/exam-events/{id}/credentials/reset", &["post"]),
    ("/exam-events/{id}/seats/generate", &["post"]),
    ("/exam-events/{id}/supervisor-slots/generate", &["post"]),
    ("/exam-rooms/{roomId}", &["patch"]),
    ("/exam-rooms/{roomId}/access-code", &["get"]),
    ("/exam-rooms/{roomId}/rotate-token", &["post"]),
    ("/exam-rooms/{roomId}/audit-logs", &["get"]),
    ("/exam-rooms/{roomId}/seats", &["get", "post"]),
    (
        "/exam-rooms/{roomId}/seats/{studentId}/allow-late",
        &["post"],
    ),
    ("/exam-rooms/{roomId}/supervisors", &["get", "post"]),
    (
        "/exam-rooms/{roomId}/supervisors/{slotId}/substitute",
        &["post"],
    ),
    ("/exam-rooms/{roomId}/extend-time", &["post"]),
    ("/exam-participant-numbers/issue", &["post"]),
    ("/exam-participant-numbers/lookup", &["post"]),
];

#[test]
fn openapi_declares_all_23_part1_operations_with_zero_router_collisions() -> TestResult {
    let doc = ExamRoomsApi::openapi();
    let spec = serde_json::to_value(&doc)?;
    let paths = spec["paths"]
        .as_object()
        .ok_or("openapi paths must be object")?;
    let mut op_count = 0_usize;
    for methods in paths.values() {
        if let Some(obj) = methods.as_object() {
            op_count += obj.len();
        }
    }
    assert_eq!(op_count, 38);

    for (route, methods) in EXPECTED_PART1_ROUTES {
        let entry = paths
            .get(*route)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("missing path {route}"))?;
        for m in *methods {
            assert!(entry.contains_key(*m), "missing {m} on {route}");
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn events_crud_type_guards_and_staffed_scoping(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    let admin_id = Uuid::new_v4();
    let tech_id = Uuid::new_v4();
    let sup_id = Uuid::new_v4();
    let grader_id = Uuid::new_v4();
    let reader_id = Uuid::new_v4();
    mount_identity(
        &mock,
        "tok-admin",
        admin_id,
        &["exam-events.manage", "exam-events.read"],
    )
    .await;
    mount_identity(&mock, "tok-tech", tech_id, &["exam-rooms.technician"]).await;
    mount_identity(&mock, "tok-sup", sup_id, &["exam-rooms.supervise"]).await;
    mount_identity(&mock, "tok-grader", grader_id, &["exam-grading.read"]).await;
    mount_identity(&mock, "tok-reader", reader_id, &["exam-rooms.read-all"]).await;

    let app = make_app(make_state(pool.clone(), &mock.uri())?);
    let sem = Uuid::new_v4();
    let now = Timestamp::now();

    let (st, body) = req_json(
        &app,
        Method::POST,
        "/exam-events",
        Some("tok-admin"),
        Some(json!({
            "semesterId": sem,
            "name": "Harian Salah",
            "type": "DAILY",
            "startsAt": now,
            "endsAt": now + SignedDuration::from_hours(3)
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "EVENT_TYPE_NOT_EXAM");

    let ev1 = seed_event(
        &app,
        "tok-admin",
        sem,
        "UTS Ganjil",
        "MIDTERM",
        now,
        now + SignedDuration::from_hours(72),
    )
    .await?;
    let ev2 = seed_event(
        &app,
        "tok-admin",
        sem,
        "PAS Ganjil",
        "FINAL",
        now + SignedDuration::from_hours(240),
        now + SignedDuration::from_hours(336),
    )
    .await?;

    let (st, body) = req_json(
        &app,
        Method::GET,
        &format!("/exam-events/{ev1}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["category"], "EXAM");
    assert_eq!(body["data"]["lateToleranceMinutes"], 30);
    assert_eq!(body["data"]["minSubmitMinutes"], 20);
    assert_eq!(body["data"]["status"], "DRAFT");

    let (st, body) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-events/{ev1}"),
        Some("tok-admin"),
        Some(json!({ "type": "FINAL", "status": "ACTIVE" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["type"], "FINAL");
    assert_eq!(body["data"]["status"], "ACTIVE");

    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, event_id, grade_id, subject_id, type, policy, starts_at, ends_at, duration_minutes, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'FINAL', '{}'::jsonb, $6, $7, 90, $8)",
    )
    .bind(Uuid::new_v4())
    .bind(sem)
    .bind(ev1)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(2)))
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let (st, body) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-events/{ev1}"),
        Some("tok-admin"),
        Some(json!({ "type": "MIDTERM" })),
    )
    .await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "EVENT_TYPE_LINKED");

    let (st, body) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-events/{ev1}"),
        Some("tok-admin"),
        Some(json!({ "type": "FINAL", "name": "PAS Terhubung" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["name"], "PAS Terhubung");

    let r1 = seed_room(&app, "tok-admin", ev1, "R01", 30, Some(tech_id)).await?;
    let r2 = seed_room(&app, "tok-admin", ev2, "R02", 30, None).await?;

    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/supervisors"),
        Some("tok-admin"),
        Some(json!({
            "scheduledUserId": sup_id,
            "startsAt": now + SignedDuration::from_hours(1),
            "endsAt": now + SignedDuration::from_hours(4),
            "reason": "Jadwal pengawas besok"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r2}/supervisors"),
        Some("tok-admin"),
        Some(json!({
            "scheduledUserId": sup_id,
            "startsAt": now - SignedDuration::from_hours(5),
            "endsAt": now - SignedDuration::from_hours(1),
            "reason": "Jadwal pengawas lalu"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, tech_list) = req_json(
        &app,
        Method::GET,
        &format!("/exam-events?semesterId={sem}&page=1&limit=10"),
        Some("tok-tech"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(tech_list["meta"]["total"], 1);
    assert_eq!(tech_list["data"][0]["id"], ev1.to_string());

    let (st, huge_page) = req_json(
        &app,
        Method::GET,
        "/exam-events?page=9223372036854775807&limit=10",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(huge_page["data"].as_array().map(Vec::len), Some(0));

    let (st, sup_list) = req_json(&app, Method::GET, "/exam-events", Some("tok-sup"), None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sup_list["meta"]["total"], 1);
    assert_eq!(sup_list["data"][0]["id"], ev1.to_string());

    let (st, denied_ev) = req_json(
        &app,
        Method::GET,
        &format!("/exam-events/{ev2}"),
        Some("tok-tech"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(denied_ev["code"], "EVENT_FORBIDDEN");

    let (st, grader_list) =
        req_json(&app, Method::GET, "/exam-events", Some("tok-grader"), None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(grader_list["meta"]["total"], 2);
    let (st, _) = req_json(
        &app,
        Method::GET,
        &format!("/exam-events/{ev1}"),
        Some("tok-grader"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, reader_rooms) = req_json(
        &app,
        Method::GET,
        &format!("/exam-events/{ev2}/rooms"),
        Some("tok-reader"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(reader_rooms["data"].as_array().map(Vec::len), Some(1));

    let (st, dup) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev1}/rooms"),
        Some("tok-admin"),
        Some(json!({ "code": "R01", "name": "Duplikat", "capacity": 20 })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(dup["code"], "DUPLICATE_ROOM_CODE");

    let (st, patched) = req_json(
        &app,
        Method::PATCH,
        &format!("/exam-rooms/{r1}"),
        Some("tok-admin"),
        Some(json!({ "name": "Lab Komputer", "building": null, "technicianUserId": null })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(patched["data"]["name"], "Lab Komputer");
    assert!(patched["data"]["building"].is_null());
    assert!(patched["data"]["technicianUserId"].is_null());

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn seats_generate_manual_distribute_and_allow_late(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    let admin_id = Uuid::new_v4();
    let tech_id = Uuid::new_v4();
    mount_identity(
        &mock,
        "tok-admin",
        admin_id,
        &["exam-events.manage", "exam-rooms.manage-all"],
    )
    .await;
    mount_identity(&mock, "tok-tech", tech_id, &["exam-rooms.technician"]).await;

    let state = make_state(pool.clone(), &mock.uri())?;
    let app = make_app(state.clone());
    let sem = Uuid::new_v4();
    let now = Timestamp::now();
    let ev = seed_event(
        &app,
        "tok-admin",
        sem,
        "UTS",
        "MIDTERM",
        now,
        now + SignedDuration::from_hours(48),
    )
    .await?;
    let r1 = seed_room(&app, "tok-admin", ev, "R01", 8, Some(tech_id)).await?;
    let r2 = seed_room(&app, "tok-admin", ev, "R02", 8, None).await?;

    let c7 = Uuid::new_v4();
    let g7 = Uuid::new_v4();
    let s_f1 = Uuid::new_v4();
    let s_m1 = Uuid::new_v4();
    let s_ghost = Uuid::new_v4();
    let u_f1 = Uuid::new_v4();
    let u_m1 = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": s_f1, "userId": u_f1, "nis": "101" },
                { "id": s_m1, "userId": u_m1, "nis": "102" }
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": u_f1, "name": "Anisa", "gender": "FEMALE" },
                { "userId": u_m1, "name": "Budi", "gender": "MALE" }
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": c7, "gradeId": g7, "academicYearId": Uuid::new_v4(), "code": "7A", "name": "7A" }]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/grades/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": g7, "level": 7, "name": "VII" }]
        })))
        .mount(&mock)
        .await;

    let gen_body = json!({
        "mode": "preview",
        "students": [
            { "studentId": s_f1, "classroomId": c7 },
            { "studentId": s_m1, "classroomId": c7 },
            { "studentId": s_ghost, "classroomId": c7 }
        ],
        "roomIds": [r1]
    });
    let (st, prev) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/seats/generate"),
        Some("tok-admin"),
        Some(gen_body.clone()),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(prev["data"]["applied"], false);
    assert_eq!(prev["data"]["seats"].as_array().map(Vec::len), Some(2));
    assert_eq!(prev["data"]["unseated"].as_array().map(Vec::len), Some(1));
    assert!(find_seat(&pool, ev, s_f1).await?.is_none());

    let mut apply_body = gen_body;
    apply_body["mode"] = json!("apply");
    let (st, applied) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/seats/generate"),
        Some("tok-admin"),
        Some(apply_body.clone()),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(applied["data"]["applied"], true);
    assert!(find_seat(&pool, ev, s_f1).await?.is_some());

    let (st, conflict) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/seats/generate"),
        Some("tok-admin"),
        Some(apply_body.clone()),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(conflict["code"], "SEATS_EXIST");

    apply_body["replaceExisting"] = json!(true);
    let (st, replaced) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/seats/generate"),
        Some("tok-admin"),
        Some(apply_body),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(replaced["data"]["applied"], true);

    let (st, seats) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{r1}/seats"),
        Some("tok-tech"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(seats["data"].as_array().map(Vec::len), Some(2));

    let s3 = Uuid::new_v4();
    let s4 = Uuid::new_v4();
    let (st, dist) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r2}/seats"),
        Some("tok-admin"),
        Some(json!({
            "students": [
                { "studentId": s3, "classroomId": c7 },
                { "studentId": s4, "classroomId": c7 }
            ],
            "roomIds": [r2],
            "interleaveByClassroom": true
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(dist["data"].as_array().map(Vec::len), Some(2));

    let (st, short_reason) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/seats/{s_f1}/allow-late"),
        Some("tok-tech"),
        Some(json!({ "reason": "123" })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(short_reason["code"], "REASON_TOO_SHORT");

    let (st, late_ok) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/seats/{s_f1}/allow-late"),
        Some("tok-tech"),
        Some(json!({ "reason": "Terlambat karena ban bocor" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(late_ok["data"]["allowLateEntry"], true);
    let seat_row = find_seat(&pool, ev, s_f1).await?.ok_or("seat missing")?;
    assert!(seat_row.allow_late_entry);

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn supervisors_tokens_audit_logs_and_extend_time(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    let admin_id = Uuid::new_v4();
    let tech_id = Uuid::new_v4();
    let other_tech_id = Uuid::new_v4();
    let sup1 = Uuid::new_v4();
    let sup2 = Uuid::new_v4();
    mount_identity(
        &mock,
        "tok-admin",
        admin_id,
        &["exam-events.manage", "exam-rooms.manage-all"],
    )
    .await;
    mount_identity(&mock, "tok-tech", tech_id, &["exam-rooms.technician"]).await;
    mount_identity(
        &mock,
        "tok-other",
        other_tech_id,
        &["exam-rooms.technician"],
    )
    .await;

    let state = make_state(pool.clone(), &mock.uri())?;
    let app = make_app(state.clone());
    let sem = Uuid::new_v4();
    let now = Timestamp::now();
    let ev = seed_event(
        &app,
        "tok-admin",
        sem,
        "PAS",
        "FINAL",
        now,
        now + SignedDuration::from_hours(72),
    )
    .await?;
    let r1 = seed_room(&app, "tok-admin", ev, "R01", 30, Some(tech_id)).await?;
    let r2 = seed_room(&app, "tok-admin", ev, "R02", 30, None).await?;

    let w1_s = now + SignedDuration::from_hours(1);
    let w1_e = now + SignedDuration::from_hours(3);
    for idx in 0..2 {
        sqlx::query(
            "INSERT INTO exam_activities
             (id, semester_id, event_id, grade_id, subject_id, type, policy, starts_at, ends_at, duration_minutes, created_by_id)
             VALUES ($1, $2, $3, $4, $5, 'FINAL', '{}'::jsonb, $6, $7, 90, $8)",
        )
        .bind(Uuid::new_v4())
        .bind(sem)
        .bind(ev)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(w1_s + SignedDuration::from_hours(24 * (idx))))
        .bind(jiff_sqlx::Timestamp::from(w1_e + SignedDuration::from_hours(24 * (idx))))
        .bind(admin_id)
        .execute(&pool)
        .await?;
    }

    let (st, gen1) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/supervisor-slots/generate"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(gen1["data"]["created"], 4);
    assert_eq!(gen1["data"]["skipped"], 0);

    let (st, gen2) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/supervisor-slots/generate"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(gen2["data"]["created"], 0);
    assert_eq!(gen2["data"]["skipped"], 4);

    let (st, assigned) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/supervisors"),
        Some("tok-admin"),
        Some(json!({
            "scheduledUserId": sup1,
            "startsAt": now - SignedDuration::from_mins(30),
            "endsAt": now + SignedDuration::from_mins(90),
            "reason": "Penugasan pengawas utama"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let slot_id = Uuid::parse_str(
        assigned["data"]["slotId"]
            .as_str()
            .ok_or("missing slotId")?,
    )?;

    let (st, wrong_room) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r2}/supervisors/{slot_id}/substitute"),
        Some("tok-admin"),
        Some(json!({ "actualUserId": sup2, "reason": "Pengganti mendadak" })),
    )
    .await?;
    assert_eq!(st, StatusCode::NOT_FOUND, "wrong_room: {wrong_room}");

    let (st, sub) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/supervisors/{slot_id}/substitute"),
        Some("tok-tech"),
        Some(json!({ "actualUserId": sup2, "reason": "Pengawas utama sakit" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(sub["data"]["scheduledUserId"], sup1.to_string());
    assert_eq!(sub["data"]["actualUserId"], sup2.to_string());

    let (st, list_sup) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{r1}/supervisors"),
        Some("tok-tech"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list_sup["data"].as_array().map(Vec::len), Some(3));

    let (st, forbidden_code) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{r1}/access-code"),
        Some("tok-other"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(forbidden_code["code"], "ROOM_FORBIDDEN");

    let (st, code_before) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{r1}/access-code"),
        Some("tok-tech"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(code_before["data"]["rotation"], 0);
    let expected_code = derive_access_code(SECRET, &room_scope(r1), 0, Timestamp::now()).code;
    assert_eq!(code_before["data"]["accessCode"], expected_code);

    let (st, code_after) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/rotate-token"),
        Some("tok-tech"),
        Some(json!({ "reason": "Token ruang bocor ke luar" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(code_after["data"]["rotation"], 1);

    let student_a = Uuid::new_v4();
    let user_a = Uuid::new_v4();
    let sched_end = now + SignedDuration::from_hours(2);
    let dl = now + SignedDuration::from_hours(1);
    let (_, sess_id) = seed_schedule_and_session(
        &pool,
        SeedSessionParams {
            semester_id: sem,
            event_id: ev,
            room_id: r1,
            student_id: student_a,
            user_id: user_a,
            seat_number: 12,
            schedule_ends: sched_end,
            deadline: dl,
        },
    )
    .await?;
    state
        .my_exams_cache
        .insert(user_a, json!({"cached": true}))
        .await;

    let (st, ext_ok) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/extend-time"),
        Some("tok-tech"),
        Some(json!({ "minutes": 15, "reason": "Listrik padam 15 menit" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ext_ok["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(ext_ok["data"][0]["sessionId"], sess_id.to_string());
    assert_eq!(ext_ok["data"][0]["extraMinutes"], 15);
    assert!(state.my_exams_cache.get(&user_a).await.is_none());

    let (st, ext_too_far) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/extend-time"),
        Some("tok-tech"),
        Some(json!({ "minutes": 100, "reason": "Melewati batas akhir jadwal" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(ext_too_far["code"], "SEAT_EXTEND_TIME_PAST_LIMIT");
    assert_eq!(ext_too_far["data"]["seatLabel"], "12");

    let (st, logs) = req_json(
        &app,
        Method::GET,
        &format!("/exam-rooms/{r1}/audit-logs"),
        Some("tok-tech"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let actions: Vec<&str> = logs["data"]
        .as_array()
        .ok_or("audit logs array")?
        .iter()
        .filter_map(|row| row["action"].as_str())
        .collect();
    assert_eq!(
        actions,
        vec![
            "ASSIGN_SUPERVISOR",
            "SUBSTITUTE_SUPERVISOR",
            "ROTATE_ROOM_TOKEN",
            "EXTEND_TIME"
        ]
    );

    Ok(())
}

struct ChunkResetResponder;

impl Respond for ChunkResetResponder {
    fn respond(&self, request: &WiremockRequest) -> ResponseTemplate {
        let parsed: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
        let ids: Vec<String> = parsed["userIds"].as_array().map_or_default(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        });
        let data: Vec<Value> = ids
            .iter()
            .enumerate()
            .map(|(i, uid)| {
                json!({
                    "userId": uid,
                    "username": format!("nis-{uid}"),
                    "password": format!("SECRET-PASS-{i}-{uid}")
                })
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": data }))
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn print_pack_single_bulk_lookup_and_credential_reset_hygiene(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    let admin_id = Uuid::new_v4();
    let tech_id = Uuid::new_v4();
    let sup_id = Uuid::new_v4();
    mount_identity(
        &mock,
        "tok-admin",
        admin_id,
        &["exam-events.manage", "exam-events.read"],
    )
    .await;

    let app = make_app(make_state(pool.clone(), &mock.uri())?);
    let sem = Uuid::new_v4();
    let now = Timestamp::now();
    let ev = seed_event(
        &app,
        "tok-admin",
        sem,
        "UAS Ganjil",
        "FINAL",
        now,
        now + SignedDuration::from_hours(48),
    )
    .await?;
    let r1 = seed_room(&app, "tok-admin", ev, "R01", 35, Some(tech_id)).await?;
    let r_empty = seed_room(&app, "tok-admin", ev, "R02", 10, None).await?;
    let class_id = Uuid::new_v4();

    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/supervisors"),
        Some("tok-admin"),
        Some(json!({
            "scheduledUserId": sup_id,
            "startsAt": now,
            "endsAt": now + SignedDuration::from_hours(2),
            "reason": "Slot cetak berita acara"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let mut student_ids = Vec::new();
    let mut student_rows = Vec::new();
    let mut profile_rows = vec![
        json!({ "userId": tech_id, "name": "Pak Teknisi" }),
        json!({ "userId": sup_id, "name": "Ustadz Ahmad" }),
    ];
    let mut seat_inputs = Vec::new();
    for i in 0..30_i32 {
        let sid = Uuid::new_v4();
        let uid = Uuid::new_v4();
        student_ids.push(sid);
        student_rows.push(json!({ "id": sid, "userId": uid, "nis": format!("241{i:03}") }));
        profile_rows.push(json!({ "userId": uid, "name": format!("Siswa {i:02}") }));
        seat_inputs.push(json!({
            "studentId": sid,
            "classroomId": class_id,
            "seatNumber": i + 1
        }));
    }
    let ghost_student = Uuid::new_v4();
    seat_inputs.push(json!({
        "studentId": ghost_student,
        "classroomId": class_id,
        "seatNumber": 31
    }));

    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/seats"),
        Some("tok-admin"),
        Some(json!({ "students": seat_inputs })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": student_rows })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": profile_rows })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": class_id, "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4(), "code": "7A", "name": "IX A" }]
        })))
        .mount(&mock)
        .await;
    let pn_entries: Vec<Value> = student_ids
        .iter()
        .take(29)
        .enumerate()
        .map(|(i, sid)| json!({ "studentId": sid, "number": format!("P-{i:03}") }))
        .collect();
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": pn_entries })))
        .expect(1)
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/accounts/passwords/reset"))
        .respond_with(ChunkResetResponder)
        .expect(2)
        .mount(&mock)
        .await;

    let (st, pack) = req_json(
        &app,
        Method::GET,
        &format!("/exam-events/{ev}/print-pack"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(pack["data"]["rooms"][0]["code"], "R01");
    assert_eq!(
        pack["data"]["rooms"][0]["technician"]["name"],
        "Pak Teknisi"
    );
    assert_eq!(
        pack["data"]["rooms"][0]["supervisors"][0]["name"],
        "Ustadz Ahmad"
    );
    let slot_id: Uuid = sqlx::query_scalar("SELECT id FROM exam_room_supervisors")
        .fetch_one(&pool)
        .await?;
    assert_eq!(
        pack["data"]["rooms"][0]["supervisors"][0]["slotId"],
        json!(slot_id)
    );
    assert_eq!(
        pack["data"]["rooms"][0]["students"][0]["participantNumber"],
        "P-000"
    );
    assert_eq!(
        pack["data"]["warnings"],
        json!([Refusal::new("STUDENTS_WITHOUT_NUMBER").with("count", 2)])
    );

    let (st, empty_pack) = req_json(
        &app,
        Method::GET,
        &format!("/exam-events/{ev}/print-pack?roomId={r_empty}"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(empty_pack["data"]["rooms"][0]["students"], json!([]));

    let (st, unconfirmed) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/credentials/reset"),
        Some("tok-admin"),
        Some(json!({ "confirm": false })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "unconfirmed: {unconfirmed}");

    let (st, headers, reset_body) = req_raw(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/credentials/reset"),
        Some("tok-admin"),
        Some(json!({ "confirm": true })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        reset_body["data"]["items"].as_array().map(Vec::len),
        Some(30)
    );
    assert_eq!(reset_body["data"]["skipped"], json!([ghost_student]));

    let recorded = mock
        .received_requests()
        .await
        .ok_or("no recorded requests")?;
    let reset_chunks: Vec<usize> = recorded
        .iter()
        .filter(|r| r.url.path() == "/accounts/passwords/reset")
        .map(|r| {
            let v: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
            v["userIds"].as_array().map_or(0, Vec::len)
        })
        .collect();
    assert_eq!(reset_chunks, vec![25, 5]);

    let audit_rows: Vec<(String, Value)> = sqlx::query_as(
        "SELECT reason, metadata FROM exam_session_audit_logs WHERE action = 'RESET_CREDENTIALS'",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(audit_rows.len(), 1);
    assert_eq!(audit_rows[0].1, json!({ "count": 30 }));
    let local_dump = format!("{} {}", audit_rows[0].0, audit_rows[0].1);
    assert!(!local_dump.contains("SECRET-PASS"));

    let mirror_payloads: Vec<String> = recorded
        .iter()
        .filter(|r| r.url.path() == "/audit-logs")
        .map(|r| String::from_utf8_lossy(&r.body).into_owned())
        .filter(|body| body.contains("exam-rooms.reset-credentials"))
        .collect();
    assert_eq!(mirror_payloads.len(), 1);
    assert!(!mirror_payloads[0].contains("SECRET-PASS"));
    assert!(!mirror_payloads[0].contains("nis-"));
    assert!(mirror_payloads[0].contains("\"count\":30"));

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn participant_numbers_proxy_room_access_and_concurrency(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    let admin_id = Uuid::new_v4();
    let grader_id = Uuid::new_v4();
    let sup_id = Uuid::new_v4();
    mount_identity(&mock, "tok-admin", admin_id, &["exam-events.manage"]).await;
    mount_identity(&mock, "tok-grader", grader_id, &["exam-grading.read"]).await;

    let sem = Uuid::new_v4();
    let s1 = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/issue"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "issued": 12, "skipped": [] } })),
        )
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "studentId": s1, "number": "241-001" }]
        })))
        .mount(&mock)
        .await;

    let app = make_app(make_state(pool.clone(), &mock.uri())?);

    let (st, issued) = req_json(
        &app,
        Method::POST,
        "/exam-participant-numbers/issue",
        Some("tok-admin"),
        Some(json!({ "semesterId": sem })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(issued["data"]["issued"], 12);

    let recorded_issue = mock.received_requests().await.unwrap_or_default();
    let issue_audits: Vec<String> = recorded_issue
        .iter()
        .filter(|r| r.url.path() == "/audit-logs")
        .map(|r| String::from_utf8_lossy(&r.body).into_owned())
        .filter(|body| body.contains("exam-rooms.issue-participant-numbers"))
        .collect();
    assert_eq!(issue_audits.len(), 1);
    assert!(issue_audits[0].contains(&sem.to_string()));
    assert!(issue_audits[0].contains("\"issued\":12"));
    assert!(issue_audits[0].contains("\"skippedCount\":0"));

    let (st, _) = req_json(
        &app,
        Method::POST,
        "/exam-participant-numbers/issue",
        Some("tok-grader"),
        Some(json!({ "semesterId": sem })),
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, looked) = req_json(
        &app,
        Method::POST,
        "/exam-participant-numbers/lookup",
        Some("tok-grader"),
        Some(json!({ "semesterId": sem, "studentIds": [s1] })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(looked["data"]["items"][0]["number"], "241-001");

    let too_many: Vec<Uuid> = (0..1001).map(|_| Uuid::new_v4()).collect();
    let (st, _) = req_json(
        &app,
        Method::POST,
        "/exam-participant-numbers/lookup",
        Some("tok-grader"),
        Some(json!({ "semesterId": sem, "studentIds": too_many })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let now = Timestamp::now();
    let ev = seed_event(
        &app,
        "tok-admin",
        sem,
        "Concurrency Event",
        "MIDTERM",
        now,
        now + SignedDuration::from_hours(24),
    )
    .await?;
    let r1 = seed_room(&app, "tok-admin", ev, "C01", 1, None).await?;
    assert!(find_room_by_id(&pool, r1).await?.is_some());

    let c_id = Uuid::new_v4();
    let seats_uri = format!("/exam-rooms/{r1}/seats");
    let req_a = req_json(
        &app,
        Method::POST,
        &seats_uri,
        Some("tok-admin"),
        Some(
            json!({ "students": [{ "studentId": Uuid::new_v4(), "classroomId": c_id, "seatNumber": 1 }] }),
        ),
    );
    let req_b = req_json(
        &app,
        Method::POST,
        &seats_uri,
        Some("tok-admin"),
        Some(
            json!({ "students": [{ "studentId": Uuid::new_v4(), "classroomId": c_id, "seatNumber": 2 }] }),
        ),
    );
    let ((st_a, _), (st_b, _)) = tokio::try_join!(req_a, req_b)?;
    let mut statuses = [st_a, st_b];
    statuses.sort_by_key(reqwest::StatusCode::as_u16);
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);

    let (st, slot_resp) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/supervisors"),
        Some("tok-admin"),
        Some(json!({
            "scheduledUserId": sup_id,
            "startsAt": now - SignedDuration::from_mins(10),
            "endsAt": now + SignedDuration::from_mins(50),
            "reason": "Slot akses pengawas aktif"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert!(slot_resp["data"]["slotId"].is_string());

    let access = RoomAccessService::new(&pool);
    let sup_user = auth_user(sup_id, &["exam-rooms.supervise"]);
    let outsider = auth_user(Uuid::new_v4(), &["exam-rooms.supervise"]);
    assert!(
        access
            .assert_can_supervise(&sup_user, r1, now)
            .await
            .is_ok()
    );
    assert!(access.assert_can_release(&sup_user, r1, now).await.is_ok());
    assert!(
        access
            .assert_can_supervise(&outsider, r1, now)
            .await
            .is_err()
    );
    assert!(RoomAccessService::assert_can_view_without_room(&sup_user).is_ok());
    assert!(RoomAccessService::assert_can_act_without_room(&sup_user).is_ok());
    assert!(
        RoomAccessService::assert_can_act_without_room(&auth_user(
            Uuid::new_v4(),
            &["exam-rooms.read-all"]
        ))
        .is_err()
    );

    let logged = write_session_audit_log(
        &pool,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id: Some(r1),
            schedule_id: None,
            action: SessionAuditAction::RotateRoomToken,
            actor_id: admin_id,
            reason: "Uji audit langsung".to_owned(),
            metadata: json!({ "ok": true }),
        },
    )
    .await?;
    assert_eq!(logged.room_id, Some(r1));

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn edge_cases_atomic_rollback_late_session_empty_reset_and_slot_race(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_audit_ok(&mock).await;
    let admin_id = Uuid::new_v4();
    mount_identity(
        &mock,
        "tok-admin",
        admin_id,
        &["exam-events.manage", "exam-rooms.manage-all"],
    )
    .await;

    let state = make_state(pool.clone(), &mock.uri())?;
    let app = make_app(state.clone());
    let sem = Uuid::new_v4();
    let now = Timestamp::now();
    let ev = seed_event(
        &app,
        "tok-admin",
        sem,
        "Edge Event",
        "MIDTERM",
        now,
        now + SignedDuration::from_hours(48),
    )
    .await?;
    let r1 = seed_room(&app, "tok-admin", ev, "E01", 10, None).await?;
    let r_empty = seed_room(&app, "tok-admin", ev, "E02", 10, None).await?;

    sqlx::query(
        "INSERT INTO exam_activities
         (id, semester_id, event_id, grade_id, subject_id, type, policy, starts_at, ends_at, duration_minutes, created_by_id)
         VALUES ($1, $2, $3, $4, $5, 'MIDTERM', '{}'::jsonb, $6, $7, 90, $8)",
    )
    .bind(Uuid::new_v4())
    .bind(sem)
    .bind(ev)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(1)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(3)))
    .bind(admin_id)
    .execute(&pool)
    .await?;

    let slot_uri = format!("/exam-events/{ev}/supervisor-slots/generate");
    let g1 = req_json(&app, Method::POST, &slot_uri, Some("tok-admin"), None);
    let g2 = req_json(&app, Method::POST, &slot_uri, Some("tok-admin"), None);
    let ((st1, b1), (st2, b2)) = tokio::try_join!(g1, g2)?;
    assert_eq!(st1, StatusCode::OK);
    assert_eq!(st2, StatusCode::OK);
    let created_sum =
        b1["data"]["created"].as_u64().unwrap_or(0) + b2["data"]["created"].as_u64().unwrap_or(0);
    assert_eq!(created_sum, 2);
    let (slot_rows,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM exam_room_supervisors WHERE room_id IN ($1, $2)")
            .bind(r1)
            .bind(r_empty)
            .fetch_one(&pool)
            .await?;
    assert_eq!(slot_rows, 2);

    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/seats"),
        Some("tok-admin"),
        Some(json!({ "students": [], "bogusExtraField": 123 })),
    )
    .await?;
    assert!(st == StatusCode::BAD_REQUEST || st == StatusCode::UNPROCESSABLE_ENTITY);

    let c1 = Uuid::new_v4();
    let s1 = Uuid::new_v4();
    let s2 = Uuid::new_v4();
    let s3 = Uuid::new_v4();
    let (st, _) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/seats"),
        Some("tok-admin"),
        Some(json!({
            "students": [{ "studentId": s1, "classroomId": c1, "seatNumber": 1 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, dup_body) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/seats"),
        Some("tok-admin"),
        Some(json!({
            "students": [
                { "studentId": s2, "classroomId": c1, "seatNumber": 2 },
                { "studentId": s3, "classroomId": c1, "seatNumber": 1 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(dup_body["code"], "SEAT_ALREADY_TAKEN");
    assert!(find_seat(&pool, ev, s2).await?.is_none());

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let sched_end = now + SignedDuration::from_hours(2);
    let (_, sess1) = seed_schedule_and_session(
        &pool,
        SeedSessionParams {
            semester_id: sem,
            event_id: ev,
            room_id: r1,
            student_id: s1,
            user_id: u1,
            seat_number: 1,
            schedule_ends: sched_end,
            deadline: now + SignedDuration::from_hours(1),
        },
    )
    .await?;
    let (_, sess2) = seed_schedule_and_session(
        &pool,
        SeedSessionParams {
            semester_id: sem,
            event_id: ev,
            room_id: r1,
            student_id: s2,
            user_id: u2,
            seat_number: 2,
            schedule_ends: sched_end,
            deadline: sched_end + SignedDuration::from_mins(25),
        },
    )
    .await?;
    state
        .my_exams_cache
        .insert(u1, json!({"stale": true}))
        .await;

    let (st, late_resp) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/seats/{s1}/allow-late"),
        Some("tok-admin"),
        Some(json!({ "reason": "Siswa terlambat masuk ruang" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(late_resp["data"]["allowLateEntry"], true);
    let (sess_late,): (bool,) =
        sqlx::query_as("SELECT allow_late_entry FROM exam_sessions WHERE id = $1")
            .bind(sess1)
            .fetch_one(&pool)
            .await?;
    assert!(sess_late);
    assert!(state.my_exams_cache.get(&u1).await.is_none());

    let (st, ext_fail) = req_json(
        &app,
        Method::POST,
        &format!("/exam-rooms/{r1}/extend-time"),
        Some("tok-admin"),
        Some(json!({ "minutes": 10, "reason": "Cek atomisitas tambah waktu" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT, "ext_fail: {ext_fail}");
    let extras: Vec<(Uuid, i32)> =
        sqlx::query_as("SELECT id, extra_minutes FROM exam_sessions WHERE id IN ($1, $2)")
            .bind(sess1)
            .bind(sess2)
            .fetch_all(&pool)
            .await?;
    assert_eq!(extras.len(), 2);
    assert!(extras.iter().all(|(_, m)| *m == 0));

    let (st, unconfirmed) = req_json(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/credentials/reset?roomId={r_empty}"),
        Some("tok-admin"),
        Some(json!({ "confirm": false })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "unconfirmed: {unconfirmed}");

    let (st, headers, empty_reset) = req_raw(
        &app,
        Method::POST,
        &format!("/exam-events/{ev}/credentials/reset?roomId={r_empty}"),
        Some("tok-admin"),
        Some(json!({ "confirm": true })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        empty_reset["data"]["items"].as_array().map(Vec::len),
        Some(0)
    );
    assert_eq!(
        empty_reset["data"]["skipped"].as_array().map(Vec::len),
        Some(0)
    );
    let recorded = mock.received_requests().await.unwrap_or_default();
    assert!(
        !recorded
            .iter()
            .any(|r| r.url.path() == "/accounts/passwords/reset")
    );

    Ok(())
}
