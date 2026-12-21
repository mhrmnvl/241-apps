mod common;

use std::collections::HashSet;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::enrollments::domain::{EnrollmentStatus, classroom_display_name};
use student_service::modules::enrollments::{
    EnrollmentsApi, bulk_router, ensure_enrollment, find_active_semester_for_student,
    list_active_for_semester, router,
};
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{
    MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state,
    sample_profile_summary,
};

fn build_app(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<MockIdentityPort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let state = build_single_server_state(pool, mock_uri, identity)?;
    Ok(router().merge(bulk_router()).with_state(state))
}

async fn insert_student(pool: &PgPool, nis: &str, nisn: &str) -> Result<(Uuid, Uuid), sqlx::Error> {
    let user_id = Uuid::new_v4();
    let student_id: Uuid = sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status) VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
    )
    .bind(user_id)
    .bind(nis)
    .bind(nisn)
    .fetch_one(pool)
    .await?;
    Ok((student_id, user_id))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov_token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    if let Some(token) = prov_token {
        builder = builder.header("x-provisioning-token", token);
    }
    let req = if let Some(payload) = body {
        builder
            .header("content-type", "application/json")
            .body(Body::from(payload.to_string()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, json))
}

async fn mount_classroom_detail(
    server: &MockServer,
    classroom_id: Uuid,
    grade_id: Uuid,
    academic_year_id: Uuid,
    capacity: i32,
    name: Option<&str>,
    grade_name: Option<&str>,
) {
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/{classroom_id}/detail")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": {
                "id": classroom_id,
                "code": "7A",
                "name": name,
                "gradeId": grade_id,
                "academicYearId": academic_year_id,
                "capacity": capacity,
                "gradeLevel": grade_name.map(|_| 7),
                "gradeName": grade_name
            }
        })))
        .mount(server)
        .await;
}

async fn mount_enrichment_mocks(
    server: &MockServer,
    profiles: Vec<Value>,
    classrooms: Vec<Value>,
    semesters: Vec<Value>,
) {
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": profiles
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": classrooms
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/semesters/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": semesters
        })))
        .mount(server)
        .await;
}

fn classroom_json(
    id: Uuid,
    grade_id: Uuid,
    academic_year_id: Uuid,
    capacity: i32,
    name: Option<&str>,
    grade_name: Option<&str>,
) -> Value {
    json!({
        "id": id,
        "code": "7A",
        "name": name,
        "gradeId": grade_id,
        "academicYearId": academic_year_id,
        "capacity": capacity,
        "gradeLevel": grade_name.map(|_| 7),
        "gradeName": grade_name
    })
}

fn semester_json(id: Uuid, academic_year_id: Uuid, is_active: bool) -> Value {
    json!({
        "id": id,
        "academicYearId": academic_year_id,
        "academicYearName": "2026/2027",
        "typeId": Uuid::new_v4(),
        "typeName": "Ganjil",
        "isActive": is_active,
        "sequence": 1
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn create_enrollment_restores_soft_deleted_row_and_rejects_live_duplicate_409(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let reader_id = Uuid::new_v4();
    let identity = Arc::new(
        MockIdentityPort::new()
            .with_user(
                "admin-token",
                admin_id,
                &[
                    "enrollments.read",
                    "enrollments.create",
                    "enrollments.update",
                    "enrollments.delete",
                ],
            )
            .with_user("read-token", reader_id, &["enrollments.read"]),
    );
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let (student_id, student_user_id) = insert_student(&pool, "241001", "0091234567").await?;
    let (student2_id, student2_user_id) = insert_student(&pool, "241002", "0091234568").await?;
    let classroom1 = Uuid::new_v4();
    let classroom2 = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();

    mount_classroom_detail(
        &server,
        classroom1,
        grade_id,
        ay_id,
        30,
        Some("A"),
        Some("Kelas 7"),
    )
    .await;
    mount_classroom_detail(
        &server,
        classroom2,
        grade_id,
        ay_id,
        30,
        Some("B"),
        Some("Kelas 7"),
    )
    .await;
    mount_enrichment_mocks(
        &server,
        vec![
            serde_json::to_value(sample_profile_summary(student_user_id, "Ahmad Fauzi"))?,
            serde_json::to_value(sample_profile_summary(student2_user_id, "Budi Santoso"))?,
        ],
        vec![
            classroom_json(classroom1, grade_id, ay_id, 30, Some("A"), Some("Kelas 7")),
            classroom_json(classroom2, grade_id, ay_id, 30, Some("B"), Some("Kelas 7")),
        ],
        vec![semester_json(semester_id, ay_id, true)],
    )
    .await;

    let (unauth_status, _) =
        send_json(&app, Method::GET, "/student-enrollments", None, None, None).await?;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    let (forbid_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments",
        Some("read-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "classroomId": classroom1,
            "semesterId": semester_id
        })),
    )
    .await?;
    assert_eq!(forbid_status, StatusCode::FORBIDDEN);

    let (create_status, created) = send_json(
        &app,
        Method::POST,
        "/student-enrollments",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "classroomId": classroom1,
            "semesterId": semester_id
        })),
    )
    .await?;
    assert_eq!(create_status, StatusCode::CREATED);
    let enrollment_id = created["data"]["id"].as_str().ok_or("missing id")?;
    assert_eq!(created["data"]["status"], "ACTIVE");
    assert_eq!(created["data"]["classroom"]["displayName"], "Kelas 7 A");
    assert_eq!(
        created["data"]["student"]["user"]["profile"]["name"],
        "Ahmad Fauzi"
    );

    let (dup_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "classroomId": classroom2,
            "semesterId": semester_id
        })),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);

    let (patch_set_status, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enrollment_id}"),
        Some("admin-token"),
        None,
        Some(json!({
            "note": "Initial note",
            "endedAt": "2026-06-30"
        })),
    )
    .await?;
    assert_eq!(patch_set_status, StatusCode::OK);
    assert_eq!(patched["data"]["note"], "Initial note");
    assert_eq!(patched["data"]["endedAt"], "2026-06-30T00:00:00Z");

    let (patch_keep_status, kept) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enrollment_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "note": "Updated note" })),
    )
    .await?;
    assert_eq!(patch_keep_status, StatusCode::OK);
    assert_eq!(kept["data"]["note"], "Updated note");
    assert_eq!(kept["data"]["endedAt"], "2026-06-30T00:00:00Z");

    let (patch_bad_date_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enrollment_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "endedAt": "not-a-date" })),
    )
    .await?;
    assert_eq!(patch_bad_date_status, StatusCode::BAD_REQUEST);

    let (patch_clear_status, cleared) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enrollment_id}"),
        Some("admin-token"),
        None,
        Some(json!({
            "note": null,
            "endedAt": null
        })),
    )
    .await?;
    assert_eq!(patch_clear_status, StatusCode::OK);
    assert!(cleared["data"]["note"].is_null());
    assert!(cleared["data"]["endedAt"].is_null());

    let (del_status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/student-enrollments/{enrollment_id}"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);

    let (get_after_del, _) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/{enrollment_id}"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(get_after_del, StatusCode::NOT_FOUND);

    let (restore_status, restored) = send_json(
        &app,
        Method::POST,
        "/student-enrollments",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "classroomId": classroom2,
            "semesterId": semester_id
        })),
    )
    .await?;
    assert_eq!(restore_status, StatusCode::CREATED);
    assert_eq!(restored["data"]["id"], enrollment_id);
    assert_eq!(restored["data"]["classroomId"], classroom2.to_string());
    assert_eq!(restored["data"]["status"], "ACTIVE");

    let (empty_bulk_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/bulk",
        Some("admin-token"),
        None,
        Some(json!({ "enrollments": [] })),
    )
    .await?;
    assert_eq!(empty_bulk_status, StatusCode::BAD_REQUEST);

    let (bulk_status, bulk_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/bulk",
        Some("admin-token"),
        None,
        Some(json!({
            "enrollments": [
                { "studentId": student_id, "classroomId": classroom1, "semesterId": semester_id },
                { "studentId": student2_id, "classroomId": classroom1, "semesterId": semester_id }
            ]
        })),
    )
    .await?;
    assert_eq!(bulk_status, StatusCode::CREATED);
    assert_eq!(bulk_body["data"]["created"], 1);
    assert_eq!(bulk_body["data"]["skipped"], 1);
    assert_eq!(
        bulk_body["data"]["errors"].as_array().map(Vec::len),
        Some(1)
    );

    let doc = serde_json::to_value(EnrollmentsApi::openapi())?;
    let op_count: usize = doc["paths"]
        .as_object()
        .ok_or("openapi paths missing")?
        .values()
        .filter_map(Value::as_object)
        .map(serde_json::Map::len)
        .sum();
    assert_eq!(op_count, 20);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_enrollment_create_and_transfer_respect_classroom_capacity_advisory_lock(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin-token",
        admin_id,
        &["enrollments.create", "enrollments.update"],
    ));
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let grade_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();
    let tight_classroom = Uuid::new_v4();
    let source_classroom = Uuid::new_v4();
    let transfer_target = Uuid::new_v4();

    mount_classroom_detail(
        &server,
        tight_classroom,
        grade_id,
        ay_id,
        2,
        Some("A"),
        Some("Kelas 7"),
    )
    .await;
    mount_classroom_detail(
        &server,
        transfer_target,
        grade_id,
        ay_id,
        2,
        Some("C"),
        Some("Kelas 7"),
    )
    .await;

    let mut create_students = Vec::new();
    let mut profiles = Vec::new();
    for idx in 0..5 {
        let (sid, uid) =
            insert_student(&pool, &format!("24110{idx}"), &format!("009200000{idx}")).await?;
        create_students.push(sid);
        profiles.push(serde_json::to_value(sample_profile_summary(
            uid,
            &format!("Student {idx}"),
        ))?);
    }

    let mut transfer_enrollment_ids = Vec::new();
    for idx in 0..4 {
        let (sid, uid) =
            insert_student(&pool, &format!("24120{idx}"), &format!("009300000{idx}")).await?;
        profiles.push(serde_json::to_value(sample_profile_summary(
            uid,
            &format!("Mover {idx}"),
        ))?);
        let eid: Uuid = sqlx::query_scalar(
            "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
        )
        .bind(sid)
        .bind(source_classroom)
        .bind(semester_id)
        .fetch_one(&pool)
        .await?;
        transfer_enrollment_ids.push(eid);
    }

    mount_enrichment_mocks(
        &server,
        profiles,
        vec![
            classroom_json(
                tight_classroom,
                grade_id,
                ay_id,
                2,
                Some("A"),
                Some("Kelas 7"),
            ),
            classroom_json(
                source_classroom,
                grade_id,
                ay_id,
                30,
                Some("B"),
                Some("Kelas 7"),
            ),
            classroom_json(
                transfer_target,
                grade_id,
                ay_id,
                2,
                Some("C"),
                Some("Kelas 7"),
            ),
        ],
        vec![semester_json(semester_id, ay_id, true)],
    )
    .await;

    let mut create_tasks = Vec::new();
    for sid in create_students {
        let app_clone = app.clone();
        create_tasks.push(tokio::spawn(async move {
            send_json(
                &app_clone,
                Method::POST,
                "/student-enrollments",
                Some("admin-token"),
                None,
                Some(json!({
                    "studentId": sid,
                    "classroomId": tight_classroom,
                    "semesterId": semester_id
                })),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }));
    }

    let mut created_count = 0;
    let mut bad_request_count = 0;
    for task in create_tasks {
        match task.await? {
            StatusCode::CREATED => created_count += 1,
            StatusCode::BAD_REQUEST => bad_request_count += 1,
            other => return Err(format!("unexpected create status {other}").into()),
        }
    }
    assert_eq!(created_count, 2);
    assert_eq!(bad_request_count, 3);

    let db_active_tight: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments WHERE classroom_id = $1 AND semester_id = $2 AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(tight_classroom)
    .bind(semester_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(db_active_tight, 2);

    let mut transfer_tasks = Vec::new();
    for eid in transfer_enrollment_ids.clone() {
        let app_clone = app.clone();
        transfer_tasks.push(tokio::spawn(async move {
            send_json(
                &app_clone,
                Method::PATCH,
                &format!("/student-enrollments/{eid}/transfer"),
                Some("admin-token"),
                None,
                Some(json!({
                    "targetClassroomId": transfer_target,
                    "note": "Race move"
                })),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }));
    }

    let mut moved_ok = 0;
    let mut moved_bad = 0;
    for task in transfer_tasks {
        match task.await? {
            StatusCode::OK => moved_ok += 1,
            StatusCode::BAD_REQUEST => moved_bad += 1,
            other => return Err(format!("unexpected transfer status {other}").into()),
        }
    }
    assert_eq!(moved_ok, 2);
    assert_eq!(moved_bad, 2);

    let db_active_target: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments WHERE classroom_id = $1 AND semester_id = $2 AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(transfer_target)
    .bind(semester_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(db_active_target, 2);

    let already_in_target: Uuid = sqlx::query_scalar(
        "SELECT id FROM student_enrollments WHERE classroom_id = $1 AND semester_id = $2 AND status = 'ACTIVE' LIMIT 1",
    )
    .bind(transfer_target)
    .bind(semester_id)
    .fetch_one(&pool)
    .await?;
    let (same_room_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{already_in_target}/transfer"),
        Some("admin-token"),
        None,
        Some(json!({
            "targetClassroomId": transfer_target,
            "note": "Same room ok"
        })),
    )
    .await?;
    assert_eq!(same_room_status, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_enrollments_clamps_limit_to_100_defaults_to_active_semester_and_formats_display_name(
    pool: PgPool,
) -> TestResult {
    assert_eq!(
        classroom_display_name(Some("Kelas 7"), Some("A")),
        "Kelas 7 A"
    );
    assert_eq!(classroom_display_name(Some("Kelas 7"), None), "Kelas 7");
    assert_eq!(classroom_display_name(None, Some("7A")), "7A");
    assert_eq!(classroom_display_name(None, None), "");

    let server = MockServer::start().await;
    let reader_id = Uuid::new_v4();
    let identity =
        Arc::new(MockIdentityPort::new().with_user("read-token", reader_id, &["enrollments.read"]));
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let ay_id = Uuid::new_v4();
    let active_sem = Uuid::new_v4();
    let old_sem = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let cls_both = Uuid::new_v4();
    let cls_grade_only = Uuid::new_v4();
    let cls_name_only = Uuid::new_v4();

    let (s1, u1) = insert_student(&pool, "241301", "0094000001").await?;
    let (s2, u2) = insert_student(&pool, "241302", "0094000002").await?;
    let (s3, u3) = insert_student(&pool, "241303", "0094000003").await?;

    sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE')",
    )
    .bind(s1)
    .bind(cls_both)
    .bind(active_sem)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE')",
    )
    .bind(s2)
    .bind(cls_grade_only)
    .bind(active_sem)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE')",
    )
    .bind(s3)
    .bind(cls_name_only)
    .bind(old_sem)
    .execute(&pool)
    .await?;

    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": semester_json(active_sem, ay_id, true)
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{ay_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                semester_json(active_sem, ay_id, true),
                semester_json(old_sem, ay_id, false)
            ]
        })))
        .mount(&server)
        .await;
    mount_enrichment_mocks(
        &server,
        vec![
            serde_json::to_value(sample_profile_summary(u1, "Aisyah"))?,
            serde_json::to_value(sample_profile_summary(u2, "Bilal"))?,
            serde_json::to_value(sample_profile_summary(u3, "Citra"))?,
        ],
        vec![
            classroom_json(cls_both, grade_id, ay_id, 30, Some("A"), Some("Kelas 7")),
            classroom_json(cls_grade_only, grade_id, ay_id, 30, None, Some("Kelas 8")),
            classroom_json(cls_name_only, grade_id, ay_id, 30, Some("Tahfidz"), None),
        ],
        vec![
            semester_json(active_sem, ay_id, true),
            semester_json(old_sem, ay_id, false),
        ],
    )
    .await;

    let (status, body) = send_json(
        &app,
        Method::GET,
        "/student-enrollments?page=1&limit=500",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["meta"]["limit"], 100);
    assert_eq!(body["meta"]["total"], 2);
    let names: HashSet<String> = body["data"]
        .as_array()
        .ok_or("data not array")?
        .iter()
        .filter_map(|item| item["classroom"]["displayName"].as_str().map(str::to_owned))
        .collect();
    assert!(names.contains("Kelas 7 A"));
    assert!(names.contains("Kelas 8"));

    let (ay_status, ay_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments?academicYearId={ay_id}&limit=0"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(ay_status, StatusCode::OK);
    assert_eq!(ay_body["meta"]["limit"], 1);
    assert_eq!(ay_body["meta"]["total"], 3);

    let foreign_sem = Uuid::new_v4();
    let (mismatch_status, mismatch_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments?academicYearId={ay_id}&semesterId={foreign_sem}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(mismatch_status, StatusCode::OK);
    assert_eq!(mismatch_body["meta"]["total"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn drop_enrollment_atomically_updates_enrollment_and_student_status_and_rejects_non_active(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin-token",
        admin_id,
        &["enrollments.update"],
    ));
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let (student_id, student_user_id) = insert_student(&pool, "241401", "0095000001").await?;
    let classroom_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();

    let enrollment_id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(&pool)
    .await?;

    mount_enrichment_mocks(
        &server,
        vec![serde_json::to_value(sample_profile_summary(
            student_user_id,
            "Dedi Kurniawan",
        ))?],
        vec![classroom_json(
            classroom_id,
            grade_id,
            ay_id,
            30,
            Some("A"),
            Some("Kelas 7"),
        )],
        vec![semester_json(semester_id, ay_id, true)],
    )
    .await;

    let (drop_status, dropped) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enrollment_id}/drop"),
        Some("admin-token"),
        None,
        Some(json!({ "note": "Pindah sekolah" })),
    )
    .await?;
    assert_eq!(drop_status, StatusCode::OK);
    assert_eq!(dropped["data"]["status"], "DROPPED");
    assert_eq!(dropped["data"]["note"], "Pindah sekolah");
    assert!(dropped["data"]["endedAt"].is_string());

    let student_status: String = sqlx::query_scalar("SELECT status FROM students WHERE id = $1")
        .bind(student_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(student_status, "DROPPED");

    let (second_drop_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enrollment_id}/drop"),
        Some("admin-token"),
        None,
        Some(json!({})),
    )
    .await?;
    assert_eq!(second_drop_status, StatusCode::BAD_REQUEST);

    let (transfer_dropped_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enrollment_id}/transfer"),
        Some("admin-token"),
        None,
        Some(json!({ "targetClassroomId": Uuid::new_v4() })),
    )
    .await?;
    assert_eq!(transfer_dropped_status, StatusCode::BAD_REQUEST);

    let (missing_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{}/drop", Uuid::new_v4()),
        Some("admin-token"),
        None,
        Some(json!({})),
    )
    .await?;
    assert_eq!(missing_status, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_transfer_rejects_mixed_semesters_400_and_reports_per_item_results(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let updater_id = Uuid::new_v4();
    let identity = Arc::new(
        MockIdentityPort::new()
            .with_user("create-token", admin_id, &["enrollments.create"])
            .with_user("update-token", updater_id, &["enrollments.update"]),
    );
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let (s1, _) = insert_student(&pool, "241501", "0096000001").await?;
    let (s2, _) = insert_student(&pool, "241502", "0096000002").await?;
    let (s3, _) = insert_student(&pool, "241503", "0096000003").await?;
    let source_cls = Uuid::new_v4();
    let target_cls = Uuid::new_v4();
    let tiny_cls = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let sem1 = Uuid::new_v4();
    let sem2 = Uuid::new_v4();

    let e1: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
    )
    .bind(s1)
    .bind(source_cls)
    .bind(sem1)
    .fetch_one(&pool)
    .await?;
    let e2_other_sem: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
    )
    .bind(s2)
    .bind(source_cls)
    .bind(sem2)
    .fetch_one(&pool)
    .await?;
    let e3_dropped: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'DROPPED') RETURNING id",
    )
    .bind(s3)
    .bind(source_cls)
    .bind(sem1)
    .fetch_one(&pool)
    .await?;
    let e2_sem1: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
    )
    .bind(s2)
    .bind(source_cls)
    .bind(sem1)
    .fetch_one(&pool)
    .await?;

    mount_classroom_detail(
        &server,
        target_cls,
        grade_id,
        ay_id,
        10,
        Some("B"),
        Some("Kelas 7"),
    )
    .await;
    mount_classroom_detail(
        &server,
        tiny_cls,
        grade_id,
        ay_id,
        1,
        Some("C"),
        Some("Kelas 7"),
    )
    .await;

    let (forbid_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/bulk-transfer",
        Some("update-token"),
        None,
        Some(json!({
            "enrollmentIds": [e1],
            "targetClassroomId": target_cls
        })),
    )
    .await?;
    assert_eq!(forbid_status, StatusCode::FORBIDDEN);

    let (mixed_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/bulk-transfer",
        Some("create-token"),
        None,
        Some(json!({
            "enrollmentIds": [e1, e2_other_sem],
            "targetClassroomId": target_cls
        })),
    )
    .await?;
    assert_eq!(mixed_status, StatusCode::BAD_REQUEST);

    let (cap_fail_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/bulk-transfer",
        Some("create-token"),
        None,
        Some(json!({
            "enrollmentIds": [e1, e2_sem1],
            "targetClassroomId": tiny_cls
        })),
    )
    .await?;
    assert_eq!(cap_fail_status, StatusCode::BAD_REQUEST);

    let missing_id = Uuid::new_v4();
    let (ok_status, body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/bulk-transfer",
        Some("create-token"),
        None,
        Some(json!({
            "enrollmentIds": [e1, e3_dropped, missing_id],
            "targetClassroomId": target_cls,
            "note": "Rebalance"
        })),
    )
    .await?;
    assert_eq!(ok_status, StatusCode::CREATED);
    assert_eq!(body["data"]["successCount"], 1);
    assert_eq!(body["data"]["failCount"], 2);
    let results = body["data"]["results"]
        .as_array()
        .ok_or("results not array")?;
    assert_eq!(results.len(), 3);
    assert!(
        results
            .iter()
            .any(|r| r["id"] == e1.to_string() && r["success"] == true)
    );
    assert!(
        results
            .iter()
            .any(|r| r["id"] == e3_dropped.to_string() && r["success"] == false)
    );
    assert!(
        results
            .iter()
            .any(|r| r["id"] == missing_id.to_string() && r["success"] == false)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_endpoints_cover_all_11_routes_and_match_library_service_by_classroom_wire_shape(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let identity = Arc::new(MockIdentityPort::new());
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let (s1, u1) = insert_student(&pool, "241601", "0097000001").await?;
    let (s2, u2) = insert_student(&pool, "241602", "0097000002").await?;
    let (s3, _u3) = insert_student(&pool, "241603", "0097000003").await?;
    let cls1 = Uuid::new_v4();
    let cls2 = Uuid::new_v4();
    let cls_empty = Uuid::new_v4();
    let target_cls1 = Uuid::new_v4();
    let sem1 = Uuid::new_v4();
    let sem2 = Uuid::new_v4();
    let sem_empty = Uuid::new_v4();

    let e1: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
    )
    .bind(s1)
    .bind(cls1)
    .bind(sem1)
    .fetch_one(&pool)
    .await?;
    let e2: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) VALUES ($1, $2, $3, 'DROPPED') RETURNING id",
    )
    .bind(s2)
    .bind(cls1)
    .bind(sem1)
    .fetch_one(&pool)
    .await?;
    let _e3_deleted: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status, deleted_at) VALUES ($1, $2, $3, 'ACTIVE', now()) RETURNING id",
    )
    .bind(s3)
    .bind(cls2)
    .bind(sem1)
    .fetch_one(&pool)
    .await?;

    let (unauth_status, _) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/active/{s1}"),
        None,
        Some("wrong-token"),
        None,
    )
    .await?;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    let (active_status, active_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/active/{s1}?semesterId={sem1}"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(active_status, StatusCode::OK);
    assert_eq!(active_body["data"]["id"], e1.to_string());
    assert_eq!(active_body["data"]["studentNis"], "241601");
    assert_eq!(active_body["data"]["studentNisn"], "0097000001");
    assert!(active_body["data"]["studentName"].is_null());
    assert!(active_body["data"]["studentGender"].is_null());

    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                sample_profile_summary(u1, "Fauzan Hakim"),
                sample_profile_summary(u2, "Gina Rahma")
            ]
        })))
        .mount(&server)
        .await;

    let (by_cls_status, by_cls) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/by-classroom/{cls1}?semesterId={sem1}"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(by_cls_status, StatusCode::OK);
    assert_eq!(by_cls["statusCode"], 200);
    let rows = by_cls["data"].as_array().ok_or("by-classroom not array")?;
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0],
        json!({
            "id": e1,
            "studentId": s1,
            "classroomId": cls1,
            "semesterId": sem1,
            "status": "ACTIVE",
            "studentUserId": u1,
            "studentNis": "241601",
            "studentNisn": "0097000001",
            "studentGender": "MALE",
            "studentName": "Fauzan Hakim"
        })
    );

    let (biodata_status, biodata) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/by-classroom/{cls1}?semesterId={sem1}&includeBiodata=true"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(biodata_status, StatusCode::OK);
    let biodata_rows = biodata["data"].as_array().ok_or("biodata not array")?;
    assert_eq!(biodata_rows.len(), 1);
    assert_eq!(biodata_rows[0]["studentBirthPlace"], "Bandung");
    assert_eq!(biodata_rows[0]["studentBirthDate"], "2011-04-12");

    let (empty_search_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/search",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({})),
    )
    .await?;
    assert_eq!(empty_search_status, StatusCode::BAD_REQUEST);

    let (search_status, search_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/search",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "classroomId": cls1, "semesterId": sem1 })),
    )
    .await?;
    assert_eq!(search_status, StatusCode::OK);
    assert_eq!(search_body["data"].as_array().map(Vec::len), Some(2));

    let (cbc_status, cbc_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/count-by-classrooms",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "classroomIds": [cls1, cls_empty], "semesterId": sem1 })),
    )
    .await?;
    assert_eq!(cbc_status, StatusCode::OK);
    assert_eq!(
        cbc_body["data"],
        json!([{ "classroomId": cls1, "count": 1 }])
    );

    let (cbs_status, cbs_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/count-by-semesters",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterIds": [sem1, sem_empty] })),
    )
    .await?;
    assert_eq!(cbs_status, StatusCode::OK);
    assert_eq!(
        cbs_body["data"],
        json!([{ "semesterId": sem1, "count": 2 }])
    );

    let (sum_status, sum_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/summary/{e1}"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(sum_status, StatusCode::OK);
    assert_eq!(sum_body["data"]["studentName"], "Fauzan Hakim");

    let (missing_sum_status, missing_sum_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/summary/{}", Uuid::new_v4()),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(missing_sum_status, StatusCode::OK);
    assert!(missing_sum_body["data"].is_null());

    let (by_ids_status, by_ids_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/by-ids",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "ids": [e1, e2] })),
    )
    .await?;
    assert_eq!(by_ids_status, StatusCode::OK);
    assert_eq!(by_ids_body["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(by_ids_body["data"][0]["id"], e1.to_string());

    let (cnt_active_status, cnt_active_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/count-active",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "ids": [e1, e2] })),
    )
    .await?;
    assert_eq!(cnt_active_status, StatusCode::OK);
    assert_eq!(cnt_active_body["data"]["count"], 1);

    let (cnt_cls_status, cnt_cls_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/count-by-classroom/{cls1}"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(cnt_cls_status, StatusCode::OK);
    assert_eq!(cnt_cls_body["data"]["count"], 2);

    let (cnt_sem_status, cnt_sem_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-enrollments/count-by-semester/{sem1}"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(cnt_sem_status, StatusCode::OK);
    assert_eq!(cnt_sem_body["data"]["count"], 2);

    let rollover_payload = json!({
        "sourceSemesterId": sem1,
        "targetSemesterId": sem2,
        "classroomIdMap": {
            cls1.to_string(): target_cls1.to_string()
        }
    });
    let (r1_status, r1_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/rollover",
        None,
        Some(PROVISIONING_TOKEN),
        Some(rollover_payload.clone()),
    )
    .await?;
    assert_eq!(r1_status, StatusCode::OK);
    assert_eq!(r1_body["data"], json!({ "created": 1, "skipped": 0 }));

    let (r2_status, r2_body) = send_json(
        &app,
        Method::POST,
        "/student-enrollments/rollover",
        None,
        Some(PROVISIONING_TOKEN),
        Some(rollover_payload),
    )
    .await?;
    assert_eq!(r2_status, StatusCode::OK);
    assert_eq!(r2_body["data"], json!({ "created": 0, "skipped": 1 }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cross_module_helpers_ensure_active_semester_and_list_active_for_semester(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let state = build_single_server_state(
        pool.clone(),
        &server.uri(),
        Arc::new(MockIdentityPort::new()),
    )?;

    let (student_id, _student_user_id) = insert_student(&pool, "241701", "0098000001").await?;
    let cls1 = Uuid::new_v4();
    let cls2 = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": null
        })))
        .expect(1)
        .up_to_n_times(1)
        .mount(&server)
        .await;

    ensure_enrollment(&state, student_id, cls1).await?;
    assert!(
        find_active_semester_for_student(&pool, student_id)
            .await?
            .is_none()
    );

    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": semester_json(sem_id, ay_id, true)
        })))
        .mount(&server)
        .await;
    mount_classroom_detail(
        &server,
        cls1,
        grade_id,
        ay_id,
        30,
        Some("A"),
        Some("Kelas 7"),
    )
    .await;
    mount_classroom_detail(
        &server,
        cls2,
        grade_id,
        ay_id,
        30,
        Some("B"),
        Some("Kelas 7"),
    )
    .await;

    ensure_enrollment(&state, student_id, cls1).await?;
    assert_eq!(
        find_active_semester_for_student(&pool, student_id).await?,
        Some((cls1, sem_id))
    );
    assert_eq!(
        list_active_for_semester(&pool, sem_id).await?,
        vec![(student_id, cls1)]
    );

    ensure_enrollment(&state, student_id, cls1).await?;
    assert_eq!(
        find_active_semester_for_student(&pool, student_id).await?,
        Some((cls1, sem_id))
    );

    ensure_enrollment(&state, student_id, cls2).await?;
    assert_eq!(
        find_active_semester_for_student(&pool, student_id).await?,
        Some((cls2, sem_id))
    );
    assert_eq!(
        list_active_for_semester(&pool, sem_id).await?,
        vec![(student_id, cls2)]
    );

    sqlx::query("UPDATE student_enrollments SET status = $1 WHERE student_id = $2")
        .bind(EnrollmentStatus::Dropped.as_str())
        .bind(student_id)
        .execute(&pool)
        .await?;
    assert!(
        find_active_semester_for_student(&pool, student_id)
            .await?
            .is_none()
    );
    assert_eq!(
        list_active_for_semester(&pool, sem_id).await?,
        Vec::<(Uuid, Uuid)>::new()
    );
    assert!(ensure_enrollment(&state, student_id, cls1).await.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_soft_delete_restore_grants_single_201_and_rejects_second_409_without_overwrite(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin_id = Uuid::new_v4();
    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin-token",
        admin_id,
        &["enrollments.create"],
    ));
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let grade_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let cls_orig = Uuid::new_v4();
    let cls_a = Uuid::new_v4();
    let cls_b = Uuid::new_v4();

    mount_classroom_detail(
        &server,
        cls_a,
        grade_id,
        ay_id,
        0,
        Some("A"),
        Some("Kelas 7"),
    )
    .await;
    mount_classroom_detail(
        &server,
        cls_b,
        grade_id,
        ay_id,
        0,
        Some("B"),
        Some("Kelas 7"),
    )
    .await;

    let mut profiles = Vec::new();
    let mut students = Vec::new();
    for idx in 0..8 {
        let (sid, uid) =
            insert_student(&pool, &format!("24180{idx}"), &format!("009900000{idx}")).await?;
        let eid: Uuid = sqlx::query_scalar(
            "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status, deleted_at) \
             VALUES ($1, $2, $3, 'ACTIVE', now()) RETURNING id",
        )
        .bind(sid)
        .bind(cls_orig)
        .bind(sem_id)
        .fetch_one(&pool)
        .await?;
        profiles.push(serde_json::to_value(sample_profile_summary(
            uid,
            &format!("Restored {idx}"),
        ))?);
        students.push((sid, eid));
    }

    mount_enrichment_mocks(
        &server,
        profiles,
        vec![
            classroom_json(cls_a, grade_id, ay_id, 0, Some("A"), Some("Kelas 7")),
            classroom_json(cls_b, grade_id, ay_id, 0, Some("B"), Some("Kelas 7")),
        ],
        vec![semester_json(sem_id, ay_id, true)],
    )
    .await;

    for (sid, eid) in students {
        let app_a = app.clone();
        let app_b = app.clone();
        let task_a = tokio::spawn(async move {
            send_json(
                &app_a,
                Method::POST,
                "/student-enrollments",
                Some("admin-token"),
                None,
                Some(json!({
                    "studentId": sid,
                    "classroomId": cls_a,
                    "semesterId": sem_id
                })),
            )
            .await
            .unwrap_or((StatusCode::INTERNAL_SERVER_ERROR, Value::Null))
        });
        let task_b = tokio::spawn(async move {
            send_json(
                &app_b,
                Method::POST,
                "/student-enrollments",
                Some("admin-token"),
                None,
                Some(json!({
                    "studentId": sid,
                    "classroomId": cls_b,
                    "semesterId": sem_id
                })),
            )
            .await
            .unwrap_or((StatusCode::INTERNAL_SERVER_ERROR, Value::Null))
        });

        let (res_a, res_b) = tokio::join!(task_a, task_b);
        let (status_a, body_a) = res_a?;
        let (status_b, body_b) = res_b?;

        let (winner_classroom, winner_body) = match (status_a, status_b) {
            (StatusCode::CREATED, StatusCode::CONFLICT) => (cls_a, body_a),
            (StatusCode::CONFLICT, StatusCode::CREATED) => (cls_b, body_b),
            other => {
                return Err(format!("expected (201, 409) or (409, 201), got {other:?}").into());
            }
        };
        assert_eq!(winner_body["data"]["id"], eid.to_string());
        assert_eq!(
            winner_body["data"]["classroomId"],
            winner_classroom.to_string()
        );

        let db_classroom: Uuid = sqlx::query_scalar(
            "SELECT classroom_id FROM student_enrollments WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(eid)
        .fetch_one(&pool)
        .await?;
        assert_eq!(db_classroom, winner_classroom);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enrollment_writes_map_missing_student_fk_to_404_and_duplicate_active_key_to_409(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin-token",
        Uuid::new_v4(),
        &["enrollments.create", "enrollments.update"],
    ));
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let grade_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let sem_1 = Uuid::new_v4();
    let sem_2 = Uuid::new_v4();
    let sem_race = Uuid::new_v4();
    let cls_unbounded = Uuid::new_v4();

    mount_classroom_detail(
        &server,
        cls_unbounded,
        grade_id,
        ay_id,
        0,
        Some("A"),
        Some("Kelas 7"),
    )
    .await;

    let (missing_status, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": Uuid::new_v4(),
            "classroomId": cls_unbounded,
            "semesterId": sem_1
        })),
    )
    .await?;
    assert_eq!(missing_status, StatusCode::NOT_FOUND);

    let (student_id, user_id) = insert_student(&pool, "241910", "0099100001").await?;
    let mut race_students = Vec::new();
    let mut profiles = vec![serde_json::to_value(sample_profile_summary(
        user_id,
        "Patch Target",
    ))?];
    for idx in 0..6 {
        let (sid, uid) =
            insert_student(&pool, &format!("24192{idx}"), &format!("009920000{idx}")).await?;
        profiles.push(serde_json::to_value(sample_profile_summary(
            uid,
            &format!("Race {idx}"),
        ))?);
        race_students.push(sid);
    }
    mount_enrichment_mocks(
        &server,
        profiles,
        vec![classroom_json(
            cls_unbounded,
            grade_id,
            ay_id,
            0,
            Some("A"),
            Some("Kelas 7"),
        )],
        vec![
            semester_json(sem_1, ay_id, true),
            semester_json(sem_2, ay_id, false),
            semester_json(sem_race, ay_id, false),
        ],
    )
    .await;

    let (c1, _) = send_json(
        &app,
        Method::POST,
        "/student-enrollments",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "classroomId": cls_unbounded,
            "semesterId": sem_1
        })),
    )
    .await?;
    assert_eq!(c1, StatusCode::CREATED);

    let (c2, b2) = send_json(
        &app,
        Method::POST,
        "/student-enrollments",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "classroomId": cls_unbounded,
            "semesterId": sem_2
        })),
    )
    .await?;
    assert_eq!(c2, StatusCode::CREATED);
    let enr_2 = b2["data"]["id"].as_str().ok_or("missing enr_2 id")?;

    let (patch_dup_status, patch_dup_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-enrollments/{enr_2}"),
        Some("admin-token"),
        None,
        Some(json!({ "semesterId": sem_1 })),
    )
    .await?;
    assert_eq!(patch_dup_status, StatusCode::CONFLICT);
    assert_eq!(patch_dup_body["code"], "DUPLICATE_ENROLLMENT");

    assert_unbounded_concurrent_create_returns_201_and_409(
        &app,
        &race_students,
        cls_unbounded,
        sem_race,
    )
    .await
}

async fn assert_unbounded_concurrent_create_returns_201_and_409(
    app: &Router,
    students: &[Uuid],
    classroom_id: Uuid,
    semester_id: Uuid,
) -> TestResult {
    for &sid in students {
        let payload = json!({
            "studentId": sid,
            "classroomId": classroom_id,
            "semesterId": semester_id
        });
        let (r1, r2) = tokio::join!(
            send_json(
                app,
                Method::POST,
                "/student-enrollments",
                Some("admin-token"),
                None,
                Some(payload.clone()),
            ),
            send_json(
                app,
                Method::POST,
                "/student-enrollments",
                Some("admin-token"),
                None,
                Some(payload),
            ),
        );
        let (s1, b1) = r1?;
        let (s2, b2) = r2?;
        let conflict_body = match (s1, s2) {
            (StatusCode::CREATED, StatusCode::CONFLICT) => b2,
            (StatusCode::CONFLICT, StatusCode::CREATED) => b1,
            other => return Err(format!("expected (201, 409) pair, got {other:?}").into()),
        };
        assert_eq!(conflict_body["code"], "DUPLICATE_ENROLLMENT");
    }
    Ok(())
}
