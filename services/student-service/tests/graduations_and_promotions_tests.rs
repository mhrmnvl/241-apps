mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::graduations::{self, GraduationsApi};
use student_service::modules::promotions::domain::{
    PromotableEnrollment, TargetClassroom, build_recommendations, is_same_section, section_of,
};
use student_service::modules::promotions::{self, PromotionsApi};
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{MockIdentityPort, TestResult, build_single_server_state, sample_profile_summary};

fn build_app(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<MockIdentityPort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let state = build_single_server_state(pool, mock_uri, identity)?;
    Ok(graduations::router()
        .merge(graduations::bulk_router())
        .merge(promotions::router())
        .merge(promotions::bulk_router())
        .with_state(state))
}

async fn insert_student(
    pool: &PgPool,
    nis: &str,
    nisn: &str,
    status: &str,
    grade_id: Option<Uuid>,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let user_id = Uuid::new_v4();
    let student_id: Uuid = sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status, grade_id) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(user_id)
    .bind(nis)
    .bind(nisn)
    .bind(status)
    .bind(grade_id)
    .fetch_one(pool)
    .await?;
    Ok((student_id, user_id))
}

async fn insert_enrollment(
    pool: &PgPool,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    status: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .bind(status)
    .fetch_one(pool)
    .await
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        builder = builder.header("authorization", format!("Bearer {token}"));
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

fn classroom_detail_json(
    id: Uuid,
    code: &str,
    grade_id: Uuid,
    academic_year_id: Uuid,
    grade_level: i32,
    grade_name: &str,
) -> Value {
    json!({
        "id": id,
        "code": code,
        "name": code,
        "gradeId": grade_id,
        "academicYearId": academic_year_id,
        "capacity": 32,
        "gradeLevel": grade_level,
        "gradeName": grade_name
    })
}

fn semester_json(id: Uuid, academic_year_id: Uuid, year_name: &str, sequence: i32) -> Value {
    json!({
        "id": id,
        "academicYearId": academic_year_id,
        "academicYearName": year_name,
        "typeId": Uuid::new_v4(),
        "typeName": if sequence == 1 { "Ganjil" } else { "Genap" },
        "isActive": sequence == 2,
        "sequence": sequence
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn graduation_candidates_selects_max_grade_level_excludes_graduated_and_attaches_latest_previous_hold(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let active_ay_id = Uuid::new_v4();
    let older_ay_id = Uuid::new_v4();
    let prev_ay_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let grade_7_id = Uuid::new_v4();
    let grade_9_id = Uuid::new_v4();
    let cls_7a = Uuid::new_v4();
    let cls_9a = Uuid::new_v4();
    let cls_9b = Uuid::new_v4();

    let (stu_7, user_7) =
        insert_student(&pool, "241001", "100001", "ACTIVE", Some(grade_7_id)).await?;
    let (stu_9_hold, user_9_hold) =
        insert_student(&pool, "241003", "100003", "ACTIVE", Some(grade_9_id)).await?;
    let (stu_9_clean, user_9_clean) =
        insert_student(&pool, "241002", "100002", "ACTIVE", Some(grade_9_id)).await?;
    let (stu_9_grad, user_9_grad) =
        insert_student(&pool, "241004", "100004", "ACTIVE", Some(grade_9_id)).await?;
    let (stu_9_dropped, _) =
        insert_student(&pool, "241005", "100005", "DROPPED", Some(grade_9_id)).await?;

    insert_enrollment(&pool, stu_7, cls_7a, sem_id, "ACTIVE").await?;
    insert_enrollment(&pool, stu_9_hold, cls_9a, sem_id, "ACTIVE").await?;
    insert_enrollment(&pool, stu_9_clean, cls_9b, sem_id, "ACTIVE").await?;
    insert_enrollment(&pool, stu_9_grad, cls_9a, sem_id, "ACTIVE").await?;
    insert_enrollment(&pool, stu_9_dropped, cls_9a, sem_id, "ACTIVE").await?;

    sqlx::query("INSERT INTO student_graduations (student_id, academic_year_id) VALUES ($1, $2)")
        .bind(stu_9_grad)
        .bind(active_ay_id)
        .execute(&pool)
        .await?;

    sqlx::query(
        "INSERT INTO student_graduation_holds (student_id, academic_year_id, reason, decided_at) \
         VALUES ($1, $2, 'Tunggakan lama', '2024-06-10T00:00:00Z'), \
                ($1, $3, 'Nilai belum lengkap', '2025-06-15T00:00:00Z')",
    )
    .bind(stu_9_hold)
    .bind(older_ay_id)
    .bind(prev_ay_id)
    .execute(&pool)
    .await?;

    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": { "id": active_ay_id, "name": "2026/2027" }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{active_ay_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                classroom_detail_json(cls_7a, "VII-A", grade_7_id, active_ay_id, 7, "VII"),
                classroom_detail_json(cls_9a, "IX-A", grade_9_id, active_ay_id, 9, "IX"),
                classroom_detail_json(cls_9b, "IX-B", grade_9_id, active_ay_id, 9, "IX")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{active_ay_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [semester_json(sem_id, active_ay_id, "2026/2027", 2)]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                sample_profile_summary(user_7, "Tujuh"),
                sample_profile_summary(user_9_clean, "Budi"),
                sample_profile_summary(user_9_hold, "Citra"),
                sample_profile_summary(user_9_grad, "Dedi")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                { "id": older_ay_id, "name": "2024/2025" },
                { "id": prev_ay_id, "name": "2025/2026" }
            ]
        })))
        .mount(&mock)
        .await;

    let identity = Arc::new(
        MockIdentityPort::new()
            .with_user("reader", Uuid::new_v4(), &["graduations.read"])
            .with_user("no-perm", Uuid::new_v4(), &["students.read"]),
    );
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (forbidden, _) = send_json(
        &app,
        Method::GET,
        "/student-graduations/candidates",
        Some("no-perm"),
        None,
    )
    .await?;
    assert_eq!(forbidden, StatusCode::FORBIDDEN);

    let (status, body) = send_json(
        &app,
        Method::GET,
        "/student-graduations/candidates",
        Some("reader"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["academicYear"]["id"], active_ay_id.to_string());
    assert_eq!(data["academicYear"]["name"], "2026/2027");
    assert_eq!(data["finalGradeName"], "IX");

    let students = data["students"].as_array().ok_or("students not array")?;
    assert_eq!(students.len(), 2);
    assert_eq!(students[0]["studentId"], stu_9_clean.to_string());
    assert_eq!(students[0]["studentName"], "Budi");
    assert_eq!(students[0]["nis"], "241002");
    assert_eq!(students[0]["classroomName"], "IX-B");
    assert!(students[0].get("previousHold").is_none());

    assert_eq!(students[1]["studentId"], stu_9_hold.to_string());
    assert_eq!(students[1]["studentName"], "Citra");
    assert_eq!(students[1]["nis"], "241003");
    assert_eq!(
        students[1]["previousHold"]["academicYearId"],
        prev_ay_id.to_string()
    );
    assert_eq!(students[1]["previousHold"]["academicYearName"], "2025/2026");
    assert_eq!(students[1]["previousHold"]["reason"], "Nilai belum lengkap");

    let empty_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": null
        })))
        .mount(&empty_mock)
        .await;
    let empty_app = build_app(
        pool,
        &empty_mock.uri(),
        Arc::new(MockIdentityPort::new().with_user(
            "reader",
            Uuid::new_v4(),
            &["graduations.read"],
        )),
    )?;
    let (empty_status, empty_body) = send_json(
        &empty_app,
        Method::GET,
        "/student-graduations/candidates",
        Some("reader"),
        None,
    )
    .await?;
    assert_eq!(empty_status, StatusCode::OK);
    assert!(empty_body["data"]["academicYear"].is_null());
    assert!(empty_body["data"]["finalGradeName"].is_null());
    assert_eq!(empty_body["data"]["students"], json!([]));

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_graduate_rejects_duplicates_or_student_in_both_lists_400_and_atomically_graduates_and_upserts_holds(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let active_ay_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let cls_id = Uuid::new_v4();

    let (stu_1, user_1) = insert_student(&pool, "241010", "100010", "ACTIVE", None).await?;
    let (stu_2, user_2) = insert_student(&pool, "241011", "100011", "ACTIVE", None).await?;
    let (stu_3, user_3) = insert_student(&pool, "241012", "100012", "ACTIVE", None).await?;
    let (stu_4, user_4) = insert_student(&pool, "241013", "100013", "ACTIVE", None).await?;

    let enr_1 = insert_enrollment(&pool, stu_1, cls_id, sem_id, "ACTIVE").await?;
    insert_enrollment(&pool, stu_2, cls_id, sem_id, "ACTIVE").await?;
    sqlx::query("INSERT INTO student_graduations (student_id, academic_year_id) VALUES ($1, $2)")
        .bind(stu_2)
        .bind(active_ay_id)
        .execute(&pool)
        .await?;

    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": { "id": active_ay_id, "name": "2026/2027" }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                sample_profile_summary(user_1, "Ahmad"),
                sample_profile_summary(user_2, "Bambang"),
                sample_profile_summary(user_3, "Cahyo"),
                sample_profile_summary(user_4, "Dina")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [{ "id": active_ay_id, "name": "2026/2027" }]
        })))
        .mount(&mock)
        .await;

    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &["graduations.create", "graduations.read"],
    ));
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (dup_stu, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({
            "students": [{ "studentId": stu_1 }, { "studentId": stu_1 }]
        })),
    )
    .await?;
    assert_eq!(dup_stu, StatusCode::BAD_REQUEST);

    let (dup_hold, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({
            "students": [{ "studentId": stu_1 }],
            "held": [
                { "studentId": stu_3, "reason": "Alasan 1" },
                { "studentId": stu_3, "reason": "Alasan 2" }
            ]
        })),
    )
    .await?;
    assert_eq!(dup_hold, StatusCode::BAD_REQUEST);

    let (overlap, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({
            "students": [{ "studentId": stu_1 }],
            "held": [{ "studentId": stu_1, "reason": "Bentrok" }]
        })),
    )
    .await?;
    assert_eq!(overlap, StatusCode::BAD_REQUEST);

    let (empty_students, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({ "students": [] })),
    )
    .await?;
    assert_eq!(empty_students, StatusCode::BAD_REQUEST);

    let (blank_reason, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({
            "students": [{ "studentId": stu_1 }],
            "held": [{ "studentId": stu_3, "reason": "   " }]
        })),
    )
    .await?;
    assert_eq!(blank_reason, StatusCode::BAD_REQUEST);

    let (status1, res1) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({
            "graduationDate": "2026-06-15",
            "students": [
                { "studentId": stu_1, "certificateNo": "DN-01/2026", "note": "Lulus baik" },
                { "studentId": stu_2 }
            ],
            "held": [
                { "studentId": stu_3, "reason": "Nilai belum lengkap" }
            ]
        })),
    )
    .await?;
    assert_eq!(status1, StatusCode::CREATED);
    assert_eq!(res1["data"]["graduated"], 1);
    assert_eq!(res1["data"]["skipped"], 1);
    assert_eq!(res1["data"]["held"], 1);

    let stu_1_status: String = sqlx::query_scalar("SELECT status FROM students WHERE id = $1")
        .bind(stu_1)
        .fetch_one(&pool)
        .await?;
    assert_eq!(stu_1_status, "GRADUATED");

    let (enr_status, ended_is_set): (String, bool) = sqlx::query_as(
        "SELECT status, ended_at IS NOT NULL FROM student_enrollments WHERE id = $1",
    )
    .bind(enr_1)
    .fetch_one(&pool)
    .await?;
    assert_eq!(enr_status, "GRADUATED");
    assert!(ended_is_set);

    let (status2, res2) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({
            "students": [{ "studentId": stu_4 }],
            "held": [{ "studentId": stu_3, "reason": "Revisi nilai tahfidz" }]
        })),
    )
    .await?;
    assert_eq!(status2, StatusCode::CREATED);
    assert_eq!(res2["data"]["graduated"], 1);
    assert_eq!(res2["data"]["held"], 1);

    let hold_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_graduation_holds WHERE student_id = $1 AND academic_year_id = $2",
    )
    .bind(stu_3)
    .bind(active_ay_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(hold_count, 1);

    let (holds_status, holds_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-graduations/holds?academicYearId={active_ay_id}"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(holds_status, StatusCode::OK);
    let holds = holds_body["data"].as_array().ok_or("holds not array")?;
    assert_eq!(holds.len(), 1);
    assert_eq!(holds[0]["studentId"], stu_3.to_string());
    assert_eq!(holds[0]["studentName"], "Cahyo");
    assert_eq!(holds[0]["academicYearName"], "2026/2027");
    assert_eq!(holds[0]["reason"], "Revisi nilai tahfidz");

    let no_ay_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": null
        })))
        .mount(&no_ay_mock)
        .await;
    let no_ay_app = build_app(
        pool,
        &no_ay_mock.uri(),
        Arc::new(MockIdentityPort::new().with_user(
            "admin",
            Uuid::new_v4(),
            &["graduations.create"],
        )),
    )?;
    let (no_ay_status, _) = send_json(
        &no_ay_app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({ "students": [{ "studentId": stu_1 }] })),
    )
    .await?;
    assert_eq!(no_ay_status, StatusCode::BAD_REQUEST);

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn graduation_crud_enforces_unique_student_409_clamps_limit_100_uses_patch_field_and_emits_certificate_no_and_note(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let cls_id = Uuid::new_v4();

    let (stu_1, user_1) = insert_student(&pool, "241020", "100020", "ACTIVE", None).await?;
    let (stu_2, user_2) = insert_student(&pool, "241021", "100021", "ACTIVE", None).await?;
    let enr_1 = insert_enrollment(&pool, stu_1, cls_id, sem_id, "ACTIVE").await?;

    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                sample_profile_summary(user_1, "Fajar Rahman"),
                sample_profile_summary(user_2, "Gita Putri")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(&mock)
        .await;

    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &[
            "graduations.read",
            "graduations.create",
            "graduations.update",
            "graduations.delete",
        ],
    ));
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (missing_stu, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations",
        Some("admin"),
        Some(json!({
            "studentId": Uuid::new_v4(),
            "academicYearId": ay_id
        })),
    )
    .await?;
    assert_eq!(missing_stu, StatusCode::NOT_FOUND);

    let (created_status, created_body) = send_json(
        &app,
        Method::POST,
        "/student-graduations",
        Some("admin"),
        Some(json!({
            "studentId": stu_1,
            "academicYearId": ay_id,
            "graduationDate": "2026-06-20",
            "certificateNo": "DN-241/2026",
            "note": "Predikat Mumtaz"
        })),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    let created = &created_body["data"];
    let grad_id = created["id"].as_str().ok_or("missing id")?;
    assert_eq!(created["graduationDate"], "2026-06-20");
    assert_eq!(created["certificateNo"], "DN-241/2026");
    assert_eq!(created["note"], "Predikat Mumtaz");
    assert!(created.get("certificateNumber").is_none());
    assert!(created.get("notes").is_none());
    assert_eq!(created["academicYear"]["name"], "2026/2027");
    assert_eq!(
        created["student"]["user"]["profile"]["name"],
        "Fajar Rahman"
    );

    let enr_status: String =
        sqlx::query_scalar("SELECT status FROM student_enrollments WHERE id = $1")
            .bind(enr_1)
            .fetch_one(&pool)
            .await?;
    assert_eq!(enr_status, "GRADUATED");

    let (dup_status, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations",
        Some("admin"),
        Some(json!({
            "studentId": stu_1,
            "academicYearId": ay_id
        })),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);

    let (second_status, _) = send_json(
        &app,
        Method::POST,
        "/student-graduations",
        Some("admin"),
        Some(json!({
            "studentId": stu_2,
            "academicYearId": ay_id
        })),
    )
    .await?;
    assert_eq!(second_status, StatusCode::CREATED);

    let (list_status, list_body) = send_json(
        &app,
        Method::GET,
        "/student-graduations?page=1&limit=500",
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(list_status, StatusCode::OK);
    assert_eq!(list_body["meta"]["limit"], 100);
    assert_eq!(list_body["meta"]["total"], 2);

    let (search_status, search_body) = send_json(
        &app,
        Method::GET,
        "/student-graduations?search=fajar",
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(search_status, StatusCode::OK);
    assert_eq!(search_body["meta"]["total"], 1);
    assert_eq!(search_body["data"][0]["id"], grad_id);

    let (patch_status, patch_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        Some(json!({
            "certificateNo": "DN-UPDATED",
            "note": null
        })),
    )
    .await?;
    assert_eq!(patch_status, StatusCode::OK);
    assert_eq!(patch_body["data"]["certificateNo"], "DN-UPDATED");
    assert!(patch_body["data"]["note"].is_null());
    assert_eq!(patch_body["data"]["graduationDate"], "2026-06-20");

    let (clear_date_status, clear_date_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        Some(json!({ "graduationDate": null })),
    )
    .await?;
    assert_eq!(clear_date_status, StatusCode::OK);
    assert!(clear_date_body["data"]["graduationDate"].is_null());
    assert_eq!(clear_date_body["data"]["certificateNo"], "DN-UPDATED");

    let (get_status, get_body) = send_json(
        &app,
        Method::GET,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(get_status, StatusCode::OK);
    assert_eq!(get_body["data"]["id"], grad_id);

    let (del_status, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);

    let (after_del, _) = send_json(
        &app,
        Method::GET,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(after_del, StatusCode::NOT_FOUND);

    let (del_again, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(del_again, StatusCode::NOT_FOUND);

    let (patch_missing, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        Some(json!({ "note": "missing" })),
    )
    .await?;
    assert_eq!(patch_missing, StatusCode::NOT_FOUND);

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn promotion_recommend_excludes_final_year_matches_classroom_section_and_attaches_report_card_averages(
    pool: PgPool,
) -> TestResult {
    assert_eq!(section_of("VII-A").as_deref(), Some("A"));
    assert_eq!(section_of("VIII - B").as_deref(), Some("B"));
    assert_eq!(section_of("IX_C").as_deref(), Some("C"));
    assert_eq!(section_of("7B").as_deref(), Some("B"));
    assert_eq!(section_of("VII"), None);
    assert!(is_same_section("VII-A", "VIII-A"));
    assert!(is_same_section("7B", "8B"));
    assert!(is_same_section("7A", "VIII - a"));
    assert!(!is_same_section("VII-A", "VIII-B"));
    assert!(!is_same_section("VII", "VIII"));

    let mock = MockServer::start().await;
    let src_ay = Uuid::new_v4();
    let tgt_ay = Uuid::new_v4();
    let sem_1 = Uuid::new_v4();
    let sem_2 = Uuid::new_v4();
    let grade_7 = Uuid::new_v4();
    let grade_8 = Uuid::new_v4();
    let grade_9 = Uuid::new_v4();

    let src_7a = Uuid::new_v4();
    let src_7b = Uuid::new_v4();
    let src_9a = Uuid::new_v4();
    let tgt_7a = Uuid::new_v4();
    let tgt_8a = Uuid::new_v4();
    let tgt_8b = Uuid::new_v4();
    let tgt_9a = Uuid::new_v4();

    let (stu_a, user_a) =
        insert_student(&pool, "241031", "100031", "ACTIVE", Some(grade_7)).await?;
    let (stu_b, user_b) =
        insert_student(&pool, "241032", "100032", "ACTIVE", Some(grade_7)).await?;
    let (stu_9, user_9) =
        insert_student(&pool, "241033", "100033", "ACTIVE", Some(grade_9)).await?;

    let enr_a = insert_enrollment(&pool, stu_a, src_7a, sem_2, "ACTIVE").await?;
    let enr_b = insert_enrollment(&pool, stu_b, src_7b, sem_2, "ACTIVE").await?;
    insert_enrollment(&pool, stu_9, src_9a, sem_2, "ACTIVE").await?;

    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{src_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                semester_json(sem_2, src_ay, "2025/2026", 2),
                semester_json(sem_1, src_ay, "2025/2026", 1)
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{src_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                classroom_detail_json(src_7a, "VII-A", grade_7, src_ay, 7, "VII"),
                classroom_detail_json(src_7b, "7B", grade_7, src_ay, 7, "VII"),
                classroom_detail_json(src_9a, "IX-A", grade_9, src_ay, 9, "IX")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{tgt_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                classroom_detail_json(tgt_7a, "VII-A", grade_7, tgt_ay, 7, "VII"),
                classroom_detail_json(tgt_8b, "8B", grade_8, tgt_ay, 8, "VIII"),
                classroom_detail_json(tgt_8a, "VIII-A", grade_8, tgt_ay, 8, "VIII"),
                classroom_detail_json(tgt_9a, "IX-A", grade_9, tgt_ay, 9, "IX")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                sample_profile_summary(user_a, "Hasan"),
                sample_profile_summary(user_b, "Indah"),
                sample_profile_summary(user_9, "Joko")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/report-cards/averages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                { "enrollmentId": enr_a, "totalAverage": 91.5 },
                { "enrollmentId": enr_b, "totalAverage": 84.0 }
            ]
        })))
        .mount(&mock)
        .await;

    let identity =
        Arc::new(MockIdentityPort::new().with_user("admin", Uuid::new_v4(), &["semesters.create"]));
    let app = build_app(pool, &mock.uri(), identity)?;

    let (same_ay_rec, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions/recommend",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": src_ay
        })),
    )
    .await?;
    assert_eq!(same_ay_rec, StatusCode::BAD_REQUEST);

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/student-promotions/recommend",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["totalStudents"], 2);
    assert_eq!(data["excludedGraduatingCount"], 1);

    let items = data["items"].as_array().ok_or("items not array")?;
    assert_eq!(items.len(), 2);

    assert_eq!(items[0]["studentId"], stu_b.to_string());
    assert_eq!(items[0]["sourceClassroomName"], "7B");
    assert_eq!(items[0]["targetClassroomId"], tgt_8b.to_string());
    assert_eq!(items[0]["targetClassroomName"], "8B");
    assert_eq!(items[0]["targetLevel"], "VIII");
    assert_eq!(items[0]["recommendedAction"], "PROMOTE");
    assert_eq!(items[0]["averageScore"], 84.0);

    assert_eq!(items[1]["studentId"], stu_a.to_string());
    assert_eq!(items[1]["sourceClassroomName"], "VII-A");
    assert_eq!(items[1]["targetClassroomId"], tgt_8a.to_string());
    assert_eq!(items[1]["targetClassroomName"], "VIII-A");
    assert_eq!(items[1]["targetLevel"], "VIII");
    assert_eq!(items[1]["recommendedAction"], "PROMOTE");
    assert_eq!(items[1]["averageScore"], 91.5);

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn promotion_preview_counts_actions_and_rejects_same_academic_year_400(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let identity = Arc::new(
        MockIdentityPort::new()
            .with_user("admin", Uuid::new_v4(), &["semesters.create"])
            .with_user("no-perm", Uuid::new_v4(), &["students.read"]),
    );
    let app = build_app(pool, &mock.uri(), identity)?;

    let ay_1 = Uuid::new_v4();
    let ay_2 = Uuid::new_v4();

    let (forbidden, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions/preview",
        Some("no-perm"),
        Some(json!({
            "sourceAcademicYearId": ay_1,
            "targetAcademicYearId": ay_2,
            "students": [{
                "studentId": Uuid::new_v4(),
                "sourceClassroomId": Uuid::new_v4(),
                "targetClassroomId": Uuid::new_v4(),
                "action": "PROMOTE"
            }]
        })),
    )
    .await?;
    assert_eq!(forbidden, StatusCode::FORBIDDEN);

    let (same_year, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions/preview",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": ay_1,
            "targetAcademicYearId": ay_1,
            "students": [{
                "studentId": Uuid::new_v4(),
                "sourceClassroomId": Uuid::new_v4(),
                "targetClassroomId": Uuid::new_v4(),
                "action": "PROMOTE"
            }]
        })),
    )
    .await?;
    assert_eq!(same_year, StatusCode::BAD_REQUEST);

    let (empty_list, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions/preview",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": ay_1,
            "targetAcademicYearId": ay_2,
            "students": []
        })),
    )
    .await?;
    assert_eq!(empty_list, StatusCode::BAD_REQUEST);

    let (ok_status, ok_body) = send_json(
        &app,
        Method::POST,
        "/student-promotions/preview",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": ay_1,
            "targetAcademicYearId": ay_2,
            "students": [
                {
                    "studentId": Uuid::new_v4(),
                    "sourceClassroomId": Uuid::new_v4(),
                    "targetClassroomId": Uuid::new_v4(),
                    "action": "PROMOTE"
                },
                {
                    "studentId": Uuid::new_v4(),
                    "sourceClassroomId": Uuid::new_v4(),
                    "targetClassroomId": Uuid::new_v4(),
                    "action": "PROMOTE"
                },
                {
                    "studentId": Uuid::new_v4(),
                    "sourceClassroomId": Uuid::new_v4(),
                    "targetClassroomId": Uuid::new_v4(),
                    "action": "REPEAT",
                    "declineReason": "Kehadiran kurang"
                }
            ]
        })),
    )
    .await?;
    assert_eq!(ok_status, StatusCode::OK);
    assert_eq!(ok_body["data"]["totalStudents"], 3);
    assert_eq!(ok_body["data"]["promotedCount"], 2);
    assert_eq!(ok_body["data"]["repeatedCount"], 1);
    assert_eq!(
        ok_body["data"]["items"],
        json!([
            { "action": "PROMOTE", "studentCount": 2 },
            { "action": "REPEAT", "studentCount": 1 }
        ])
    );

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn promotion_execute_validates_levels_and_repeat_decline_reason_and_moves_enrollments_and_student_grade_atomically(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let src_ay = Uuid::new_v4();
    let tgt_ay = Uuid::new_v4();
    let src_sem = Uuid::new_v4();
    let tgt_sem_1 = Uuid::new_v4();
    let tgt_sem_2 = Uuid::new_v4();
    let grade_7 = Uuid::new_v4();
    let grade_8 = Uuid::new_v4();
    let src_7a = Uuid::new_v4();
    let tgt_7a = Uuid::new_v4();
    let tgt_8a = Uuid::new_v4();

    let (stu_promote, _) =
        insert_student(&pool, "241041", "100041", "ACTIVE", Some(grade_7)).await?;
    let (stu_repeat, _) =
        insert_student(&pool, "241042", "100042", "ACTIVE", Some(grade_7)).await?;
    let (stu_already, _) =
        insert_student(&pool, "241043", "100043", "ACTIVE", Some(grade_7)).await?;
    let (stu_no_src, _) =
        insert_student(&pool, "241044", "100044", "ACTIVE", Some(grade_7)).await?;

    let src_enr_promote = insert_enrollment(&pool, stu_promote, src_7a, src_sem, "ACTIVE").await?;
    let src_enr_repeat = insert_enrollment(&pool, stu_repeat, src_7a, src_sem, "ACTIVE").await?;
    insert_enrollment(&pool, stu_already, src_7a, src_sem, "ACTIVE").await?;
    insert_enrollment(&pool, stu_already, tgt_8a, tgt_sem_1, "ACTIVE").await?;

    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{src_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [semester_json(src_sem, src_ay, "2025/2026", 2)]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{tgt_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                semester_json(tgt_sem_2, tgt_ay, "2026/2027", 2),
                semester_json(tgt_sem_1, tgt_ay, "2026/2027", 1)
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                classroom_detail_json(src_7a, "VII-A", grade_7, src_ay, 7, "VII"),
                classroom_detail_json(tgt_7a, "VII-A", grade_7, tgt_ay, 7, "VII"),
                classroom_detail_json(tgt_8a, "VIII-A", grade_8, tgt_ay, 8, "VIII")
            ]
        })))
        .mount(&mock)
        .await;

    let identity =
        Arc::new(MockIdentityPort::new().with_user("admin", Uuid::new_v4(), &["semesters.create"]));
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (bad_promote_level, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [{
                "studentId": stu_promote,
                "sourceClassroomId": src_7a,
                "targetClassroomId": tgt_7a,
                "action": "PROMOTE"
            }]
        })),
    )
    .await?;
    assert_eq!(bad_promote_level, StatusCode::BAD_REQUEST);

    let (bad_repeat_level, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [{
                "studentId": stu_repeat,
                "sourceClassroomId": src_7a,
                "targetClassroomId": tgt_8a,
                "action": "REPEAT",
                "declineReason": "Nilai kurang"
            }]
        })),
    )
    .await?;
    assert_eq!(bad_repeat_level, StatusCode::BAD_REQUEST);

    let (missing_reason, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [{
                "studentId": stu_repeat,
                "sourceClassroomId": src_7a,
                "targetClassroomId": tgt_7a,
                "action": "REPEAT",
                "declineReason": "   "
            }]
        })),
    )
    .await?;
    assert_eq!(missing_reason, StatusCode::BAD_REQUEST);

    let (missing_cls, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [{
                "studentId": stu_promote,
                "sourceClassroomId": Uuid::new_v4(),
                "targetClassroomId": tgt_8a,
                "action": "PROMOTE"
            }]
        })),
    )
    .await?;
    assert_eq!(missing_cls, StatusCode::NOT_FOUND);

    let (wrong_ay_cls, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [{
                "studentId": stu_promote,
                "sourceClassroomId": tgt_7a,
                "targetClassroomId": tgt_8a,
                "action": "PROMOTE"
            }]
        })),
    )
    .await?;
    assert_eq!(wrong_ay_cls, StatusCode::BAD_REQUEST);

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [
                {
                    "studentId": stu_promote,
                    "sourceClassroomId": src_7a,
                    "targetClassroomId": tgt_8a,
                    "action": "PROMOTE"
                },
                {
                    "studentId": stu_repeat,
                    "sourceClassroomId": src_7a,
                    "targetClassroomId": tgt_7a,
                    "action": "REPEAT",
                    "declineReason": "Nilai di bawah KKM"
                },
                {
                    "studentId": stu_already,
                    "sourceClassroomId": src_7a,
                    "targetClassroomId": tgt_8a,
                    "action": "PROMOTE"
                },
                {
                    "studentId": stu_no_src,
                    "sourceClassroomId": src_7a,
                    "targetClassroomId": tgt_8a,
                    "action": "PROMOTE"
                }
            ]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["promoted"], 1);
    assert_eq!(body["data"]["repeated"], 1);
    assert_eq!(body["data"]["skipped"], 2);

    let (prom_src_status, prom_ended): (String, bool) = sqlx::query_as(
        "SELECT status, ended_at IS NOT NULL FROM student_enrollments WHERE id = $1",
    )
    .bind(src_enr_promote)
    .fetch_one(&pool)
    .await?;
    assert_eq!(prom_src_status, "PROMOTED");
    assert!(prom_ended);

    let (rep_src_status, rep_note): (String, Option<String>) =
        sqlx::query_as("SELECT status, note FROM student_enrollments WHERE id = $1")
            .bind(src_enr_repeat)
            .fetch_one(&pool)
            .await?;
    assert_eq!(rep_src_status, "REPEATED");
    assert_eq!(rep_note.as_deref(), Some("Nilai di bawah KKM"));

    let prom_new_classroom: Uuid = sqlx::query_scalar(
        "SELECT classroom_id FROM student_enrollments \
         WHERE student_id = $1 AND semester_id = $2 AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(stu_promote)
    .bind(tgt_sem_1)
    .fetch_one(&pool)
    .await?;
    assert_eq!(prom_new_classroom, tgt_8a);

    let prom_grade: Option<Uuid> =
        sqlx::query_scalar("SELECT grade_id FROM students WHERE id = $1")
            .bind(stu_promote)
            .fetch_one(&pool)
            .await?;
    assert_eq!(prom_grade, Some(grade_8));

    let rep_grade: Option<Uuid> = sqlx::query_scalar("SELECT grade_id FROM students WHERE id = $1")
        .bind(stu_repeat)
        .fetch_one(&pool)
        .await?;
    assert_eq!(rep_grade, Some(grade_7));

    let grad_doc = serde_json::to_value(GraduationsApi::openapi())?;
    let grad_ops: usize = grad_doc["paths"]
        .as_object()
        .ok_or("graduations openapi paths missing")?
        .values()
        .filter_map(Value::as_object)
        .map(serde_json::Map::len)
        .sum();
    assert_eq!(grad_ops, 8);

    let promo_doc = serde_json::to_value(PromotionsApi::openapi())?;
    let promo_ops: usize = promo_doc["paths"]
        .as_object()
        .ok_or("promotions openapi paths missing")?
        .values()
        .filter_map(Value::as_object)
        .map(serde_json::Map::len)
        .sum();
    assert_eq!(promo_ops, 3);

    Ok(())
}

fn sample_promotable(
    nis: &str,
    name: &str,
    code: &str,
    level: i32,
    grade: &str,
) -> PromotableEnrollment {
    PromotableEnrollment {
        student_id: Uuid::new_v4(),
        student_name: name.to_owned(),
        nis: nis.to_owned(),
        source_classroom_id: Uuid::new_v4(),
        source_classroom_code: code.to_owned(),
        source_grade_level: level,
        source_grade_name: grade.to_owned(),
        average_score: Some(85.0),
    }
}

fn target_room(id: Uuid, code: &str, level: i32, grade: &str) -> TargetClassroom {
    TargetClassroom {
        id,
        code: code.to_owned(),
        grade_level: level,
        grade_name: grade.to_owned(),
    }
}

#[test]
fn promotion_recommend_handles_partial_and_empty_target_classrooms_correctly() {
    let tgt_7a = Uuid::new_v4();
    let tgt_8a = Uuid::new_v4();
    let tgt_9a = Uuid::new_v4();
    let enrollments = vec![
        sample_promotable("241101", "Ali", "VII-A", 7, "VII"),
        sample_promotable("241102", "Budi", "VIII-A", 8, "VIII"),
        sample_promotable("241103", "Citra", "IX-A", 9, "IX"),
    ];

    let missing_grade_7 = build_recommendations(
        enrollments.clone(),
        &[
            target_room(tgt_8a, "VIII-A", 8, "VIII"),
            target_room(tgt_9a, "IX-A", 9, "IX"),
        ],
    );
    assert_eq!(missing_grade_7.excluded_graduating_count, 1);
    assert_eq!(missing_grade_7.total_students, 2);
    assert_eq!(missing_grade_7.items[0].target_classroom_id, Some(tgt_8a));
    assert_eq!(missing_grade_7.items[1].target_classroom_id, Some(tgt_9a));

    let missing_grade_9 = build_recommendations(
        enrollments.clone(),
        &[
            target_room(tgt_7a, "VII-A", 7, "VII"),
            target_room(tgt_8a, "VIII-A", 8, "VIII"),
        ],
    );
    assert_eq!(missing_grade_9.excluded_graduating_count, 1);
    assert_eq!(missing_grade_9.total_students, 2);
    assert_eq!(missing_grade_9.items[0].target_classroom_id, Some(tgt_8a));
    assert_eq!(missing_grade_9.items[1].target_classroom_id, None);

    let empty_targets = build_recommendations(enrollments, &[]);
    assert_eq!(empty_targets.excluded_graduating_count, 1);
    assert_eq!(empty_targets.total_students, 2);
    assert_eq!(empty_targets.items[0].target_classroom_id, None);
    assert_eq!(empty_targets.items[1].target_classroom_id, None);
}

#[sqlx::test(migrations = "./migrations")]
async fn promotion_execute_skips_soft_deleted_students_and_preserves_enrollment_note_on_promote(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let src_ay = Uuid::new_v4();
    let tgt_ay = Uuid::new_v4();
    let src_sem_only_deleted = Uuid::new_v4();
    let src_sem_live = Uuid::new_v4();
    let tgt_sem = Uuid::new_v4();
    let grade_7 = Uuid::new_v4();
    let grade_8 = Uuid::new_v4();
    let src_7a = Uuid::new_v4();
    let tgt_8a = Uuid::new_v4();

    let (stu_active, _) =
        insert_student(&pool, "241201", "100201", "ACTIVE", Some(grade_7)).await?;
    let (stu_deleted, _) =
        insert_student(&pool, "241202", "100202", "ACTIVE", Some(grade_7)).await?;
    let (stu_dropped, _) =
        insert_student(&pool, "241203", "100203", "DROPPED", Some(grade_7)).await?;

    sqlx::query("UPDATE students SET deleted_at = now() WHERE id = $1")
        .bind(stu_deleted)
        .execute(&pool)
        .await?;

    let enr_active = insert_enrollment(&pool, stu_active, src_7a, src_sem_live, "ACTIVE").await?;
    sqlx::query("UPDATE student_enrollments SET note = 'Catatan wali kelas' WHERE id = $1")
        .bind(enr_active)
        .execute(&pool)
        .await?;
    insert_enrollment(&pool, stu_deleted, src_7a, src_sem_live, "ACTIVE").await?;
    insert_enrollment(&pool, stu_deleted, src_7a, src_sem_only_deleted, "ACTIVE").await?;
    insert_enrollment(&pool, stu_dropped, src_7a, src_sem_live, "ACTIVE").await?;

    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{src_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                semester_json(src_sem_only_deleted, src_ay, "2025/2026", 2),
                semester_json(src_sem_live, src_ay, "2025/2026", 1)
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{tgt_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [semester_json(tgt_sem, tgt_ay, "2026/2027", 1)]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                classroom_detail_json(src_7a, "VII-A", grade_7, src_ay, 7, "VII"),
                classroom_detail_json(tgt_8a, "VIII-A", grade_8, tgt_ay, 8, "VIII")
            ]
        })))
        .mount(&mock)
        .await;

    let identity =
        Arc::new(MockIdentityPort::new().with_user("admin", Uuid::new_v4(), &["semesters.create"]));
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [
                {
                    "studentId": stu_active,
                    "sourceClassroomId": src_7a,
                    "targetClassroomId": tgt_8a,
                    "action": "PROMOTE",
                    "declineReason": "Harus diabaikan saat PROMOTE"
                },
                {
                    "studentId": stu_deleted,
                    "sourceClassroomId": src_7a,
                    "targetClassroomId": tgt_8a,
                    "action": "PROMOTE"
                },
                {
                    "studentId": stu_dropped,
                    "sourceClassroomId": src_7a,
                    "targetClassroomId": tgt_8a,
                    "action": "PROMOTE"
                }
            ]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["promoted"], 1);
    assert_eq!(body["data"]["repeated"], 0);
    assert_eq!(body["data"]["skipped"], 2);

    let preserved_note: Option<String> =
        sqlx::query_scalar("SELECT note FROM student_enrollments WHERE id = $1")
            .bind(enr_active)
            .fetch_one(&pool)
            .await?;
    assert_eq!(preserved_note.as_deref(), Some("Catatan wali kelas"));

    let inactive_target_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments \
         WHERE semester_id = $1 AND student_id = ANY($2)",
    )
    .bind(tgt_sem)
    .bind(vec![stu_deleted, stu_dropped])
    .fetch_one(&pool)
    .await?;
    assert_eq!(inactive_target_count, 0);

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_graduate_skips_soft_deleted_graduation_row_and_concurrent_duplicates_without_409(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let active_ay_id = Uuid::new_v4();

    let (stu_soft_grad, _) = insert_student(&pool, "241301", "100301", "ACTIVE", None).await?;
    let (stu_fresh, _) = insert_student(&pool, "241302", "100302", "ACTIVE", None).await?;
    let (stu_race, _) = insert_student(&pool, "241303", "100303", "ACTIVE", None).await?;

    sqlx::query(
        "INSERT INTO student_graduations (student_id, academic_year_id, deleted_at) \
         VALUES ($1, $2, now())",
    )
    .bind(stu_soft_grad)
    .bind(active_ay_id)
    .execute(&pool)
    .await?;

    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": { "id": active_ay_id, "name": "2026/2027" }
        })))
        .mount(&mock)
        .await;

    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &["graduations.create"],
    ));
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/student-graduations/bulk",
        Some("admin"),
        Some(json!({
            "students": [
                { "studentId": stu_soft_grad },
                { "studentId": stu_fresh }
            ]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["graduated"], 1);
    assert_eq!(body["data"]["skipped"], 1);
    assert_eq!(body["data"]["held"], 0);

    let soft_grad_status: String = sqlx::query_scalar("SELECT status FROM students WHERE id = $1")
        .bind(stu_soft_grad)
        .fetch_one(&pool)
        .await?;
    assert_eq!(soft_grad_status, "ACTIVE");

    let payload = json!({ "students": [{ "studentId": stu_race }] });
    let (res_a, res_b) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/student-graduations/bulk",
            Some("admin"),
            Some(payload.clone()),
        ),
        send_json(
            &app,
            Method::POST,
            "/student-graduations/bulk",
            Some("admin"),
            Some(payload),
        ),
    );
    let (status_a, body_a) = res_a?;
    let (status_b, body_b) = res_b?;
    assert_eq!(status_a, StatusCode::CREATED);
    assert_eq!(status_b, StatusCode::CREATED);

    let total_graduated = body_a["data"]["graduated"].as_u64().ok_or("graduated a")?
        + body_b["data"]["graduated"].as_u64().ok_or("graduated b")?;
    let total_skipped = body_a["data"]["skipped"].as_u64().ok_or("skipped a")?
        + body_b["data"]["skipped"].as_u64().ok_or("skipped b")?;
    assert_eq!(total_graduated, 1);
    assert_eq!(total_skipped, 1);

    Ok(())
}

fn nullable_grade_classroom_json(
    id: Uuid,
    code: &str,
    grade_id: Uuid,
    academic_year_id: Uuid,
    grade_level: Option<i32>,
    grade_name: Option<&str>,
) -> Value {
    json!({
        "id": id,
        "code": code,
        "name": code,
        "gradeId": grade_id,
        "academicYearId": academic_year_id,
        "capacity": 32,
        "gradeLevel": grade_level,
        "gradeName": grade_name
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn graduation_patch_cannot_reassign_student_id_and_bulk_graduate_handles_reversed_concurrent_batches(
    pool: PgPool,
) -> TestResult {
    let grad_doc = serde_json::to_value(GraduationsApi::openapi())?;
    let update_props = grad_doc
        .pointer("/components/schemas/UpdateStudentGraduationInput/properties")
        .and_then(Value::as_object)
        .ok_or("missing UpdateStudentGraduationInput properties")?;
    assert!(!update_props.contains_key("studentId"));
    assert!(update_props.contains_key("graduationDate"));
    assert!(update_props.contains_key("certificateNo"));
    assert!(update_props.contains_key("note"));

    let mock = MockServer::start().await;
    let ay_id = Uuid::new_v4();
    let (stu_1, user_1) = insert_student(&pool, "241401", "100401", "ACTIVE", None).await?;
    let (stu_2, user_2) = insert_student(&pool, "241402", "100402", "ACTIVE", None).await?;
    let (stu_a, _) = insert_student(&pool, "241403", "100403", "ACTIVE", None).await?;
    let (stu_b, _) = insert_student(&pool, "241404", "100404", "ACTIVE", None).await?;
    let (stu_c, _) = insert_student(&pool, "241405", "100405", "ACTIVE", None).await?;
    let (stu_d, _) = insert_student(&pool, "241406", "100406", "ACTIVE", None).await?;

    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": { "id": ay_id, "name": "2026/2027" }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                sample_profile_summary(user_1, "Owner Student"),
                sample_profile_summary(user_2, "Other Student")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(&mock)
        .await;

    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &["graduations.create", "graduations.update"],
    ));
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (create_status, created) = send_json(
        &app,
        Method::POST,
        "/student-graduations",
        Some("admin"),
        Some(json!({ "studentId": stu_1, "academicYearId": ay_id })),
    )
    .await?;
    assert_eq!(create_status, StatusCode::CREATED);
    let grad_id = created["data"]["id"].as_str().ok_or("missing grad_id")?;

    let (patch_status, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-graduations/{grad_id}"),
        Some("admin"),
        Some(json!({ "studentId": stu_2, "note": "Keep owner" })),
    )
    .await?;
    assert_eq!(patch_status, StatusCode::OK);
    assert_eq!(patched["data"]["studentId"], stu_1.to_string());
    assert_eq!(patched["data"]["note"], "Keep owner");

    let db_owner: Uuid =
        sqlx::query_scalar("SELECT student_id FROM student_graduations WHERE id = $1::uuid")
            .bind(grad_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(db_owner, stu_1);
    let stu_2_status: String = sqlx::query_scalar("SELECT status FROM students WHERE id = $1")
        .bind(stu_2)
        .fetch_one(&pool)
        .await?;
    assert_eq!(stu_2_status, "ACTIVE");

    let batch_ab = json!({
        "students": [{ "studentId": stu_a }, { "studentId": stu_b }],
        "held": [
            { "studentId": stu_c, "reason": "Reason C1" },
            { "studentId": stu_d, "reason": "Reason D1" }
        ]
    });
    let batch_ba = json!({
        "students": [{ "studentId": stu_b }, { "studentId": stu_a }],
        "held": [
            { "studentId": stu_d, "reason": "Reason D2" },
            { "studentId": stu_c, "reason": "Reason C2" }
        ]
    });
    let (res_ab, res_ba) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/student-graduations/bulk",
            Some("admin"),
            Some(batch_ab),
        ),
        send_json(
            &app,
            Method::POST,
            "/student-graduations/bulk",
            Some("admin"),
            Some(batch_ba),
        ),
    );
    let (s_ab, b_ab) = res_ab?;
    let (s_ba, b_ba) = res_ba?;
    assert_eq!(s_ab, StatusCode::CREATED);
    assert_eq!(s_ba, StatusCode::CREATED);
    let total_grad = b_ab["data"]["graduated"].as_u64().ok_or("grad ab")?
        + b_ba["data"]["graduated"].as_u64().ok_or("grad ba")?;
    assert_eq!(total_grad, 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn promotions_and_graduations_reject_or_skip_classrooms_with_null_grade_level(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let src_ay = Uuid::new_v4();
    let tgt_ay = Uuid::new_v4();
    let src_sem = Uuid::new_v4();
    let tgt_sem = Uuid::new_v4();
    let grade_7 = Uuid::new_v4();
    let grade_8 = Uuid::new_v4();
    let grade_9 = Uuid::new_v4();
    let grade_unassigned = Uuid::new_v4();
    let cls_src_null = Uuid::new_v4();
    let cls_src_7 = Uuid::new_v4();
    let cls_src_9 = Uuid::new_v4();
    let cls_tgt_null = Uuid::new_v4();
    let cls_tgt_8 = Uuid::new_v4();

    let (stu_null, user_null) = insert_student(&pool, "241501", "100501", "ACTIVE", None).await?;
    let (stu_7, user_7) =
        insert_student(&pool, "241502", "100502", "ACTIVE", Some(grade_7)).await?;
    let (stu_9, user_9) =
        insert_student(&pool, "241503", "100503", "ACTIVE", Some(grade_9)).await?;
    insert_enrollment(&pool, stu_null, cls_src_null, src_sem, "ACTIVE").await?;
    insert_enrollment(&pool, stu_7, cls_src_7, src_sem, "ACTIVE").await?;
    insert_enrollment(&pool, stu_9, cls_src_9, src_sem, "ACTIVE").await?;

    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{src_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [semester_json(src_sem, src_ay, "2025/2026", 2)]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{tgt_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [semester_json(tgt_sem, tgt_ay, "2026/2027", 1)]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                nullable_grade_classroom_json(cls_src_null, "NULL-A", grade_unassigned, src_ay, None, None),
                nullable_grade_classroom_json(cls_tgt_null, "NULL-B", grade_unassigned, tgt_ay, None, None),
                classroom_detail_json(cls_tgt_8, "VIII-A", grade_8, tgt_ay, 8, "VIII")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{src_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                nullable_grade_classroom_json(cls_src_null, "NULL-A", grade_unassigned, src_ay, None, None),
                classroom_detail_json(cls_src_7, "VII-A", grade_7, src_ay, 7, "VII"),
                classroom_detail_json(cls_src_9, "IX-A", grade_9, src_ay, 9, "IX")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{tgt_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                nullable_grade_classroom_json(cls_tgt_null, "NULL-B", grade_unassigned, tgt_ay, None, None),
                classroom_detail_json(cls_tgt_8, "VIII-A", grade_8, tgt_ay, 8, "VIII")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [
                sample_profile_summary(user_null, "Unassigned"),
                sample_profile_summary(user_7, "Tujuh"),
                sample_profile_summary(user_9, "Sembilan")
            ]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/report-cards/averages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": []
        })))
        .mount(&mock)
        .await;

    let identity = Arc::new(MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &["semesters.create", "graduations.read"],
    ));
    let app = build_app(pool.clone(), &mock.uri(), identity)?;

    let (repeat_null_status, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [{
                "studentId": stu_null,
                "sourceClassroomId": cls_src_null,
                "targetClassroomId": cls_tgt_null,
                "action": "REPEAT",
                "declineReason": "No grade level"
            }]
        })),
    )
    .await?;
    assert_eq!(repeat_null_status, StatusCode::BAD_REQUEST);

    let (promote_null_status, _) = send_json(
        &app,
        Method::POST,
        "/student-promotions",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay,
            "students": [{
                "studentId": stu_null,
                "sourceClassroomId": cls_src_null,
                "targetClassroomId": cls_tgt_8,
                "action": "PROMOTE"
            }]
        })),
    )
    .await?;
    assert_eq!(promote_null_status, StatusCode::BAD_REQUEST);

    let (rec_status, rec_body) = send_json(
        &app,
        Method::POST,
        "/student-promotions/recommend",
        Some("admin"),
        Some(json!({
            "sourceAcademicYearId": src_ay,
            "targetAcademicYearId": tgt_ay
        })),
    )
    .await?;
    assert_eq!(rec_status, StatusCode::OK);
    assert_eq!(rec_body["data"]["totalStudents"], 1);
    assert_eq!(rec_body["data"]["excludedGraduatingCount"], 1);
    assert_eq!(rec_body["data"]["items"][0]["studentId"], stu_7.to_string());
    assert_eq!(
        rec_body["data"]["items"][0]["targetClassroomId"],
        cls_tgt_8.to_string()
    );

    assert_graduation_candidates_skip_null_grade_classrooms(&pool, cls_src_null, src_sem).await?;
    assert_graduation_candidates_all_null_grade_returns_empty(&pool, cls_src_null, src_sem).await
}

async fn mount_candidates_mocks(
    mock: &MockServer,
    active_ay: Uuid,
    src_sem: Uuid,
    classrooms: Value,
    profiles: Option<Value>,
) {
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": { "id": active_ay, "name": "2026/2027" }
        })))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{active_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [semester_json(src_sem, active_ay, "2026/2027", 2)]
        })))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{active_ay}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": classrooms
        })))
        .mount(mock)
        .await;
    if let Some(profile_rows) = profiles {
        Mock::given(method("POST"))
            .and(path("/profiles/batch"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "statusCode": 200,
                "data": profile_rows
            })))
            .mount(mock)
            .await;
    }
}

async fn fetch_graduation_candidates(
    pool: &PgPool,
    mock_uri: &str,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let app = build_app(
        pool.clone(),
        mock_uri,
        Arc::new(MockIdentityPort::new().with_user(
            "reader",
            Uuid::new_v4(),
            &["graduations.read"],
        )),
    )?;
    send_json(
        &app,
        Method::GET,
        "/student-graduations/candidates",
        Some("reader"),
        None,
    )
    .await
}

async fn assert_graduation_candidates_skip_null_grade_classrooms(
    pool: &PgPool,
    cls_src_null: Uuid,
    src_sem: Uuid,
) -> TestResult {
    let mock = MockServer::start().await;
    let active_ay = Uuid::new_v4();
    let cls_neg = Uuid::new_v4();
    let (stu_neg, user_neg) = insert_student(pool, "241509", "100509", "ACTIVE", None).await?;
    insert_enrollment(pool, stu_neg, cls_neg, src_sem, "ACTIVE").await?;

    mount_candidates_mocks(
        &mock,
        active_ay,
        src_sem,
        json!([
            nullable_grade_classroom_json(
                cls_src_null,
                "NULL-A",
                Uuid::new_v4(),
                active_ay,
                None,
                None
            ),
            nullable_grade_classroom_json(
                cls_neg,
                "NEG-A",
                Uuid::new_v4(),
                active_ay,
                Some(-1),
                Some("Pra")
            )
        ]),
        Some(json!([sample_profile_summary(user_neg, "Neg Level")])),
    )
    .await;

    let (status, body) = fetch_graduation_candidates(pool, &mock.uri()).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["finalGradeName"], "Pra");
    let students = body["data"]["students"]
        .as_array()
        .ok_or("missing students array")?;
    assert_eq!(students.len(), 1);
    assert_eq!(students[0]["studentId"], stu_neg.to_string());
    Ok(())
}

async fn assert_graduation_candidates_all_null_grade_returns_empty(
    pool: &PgPool,
    cls_src_null: Uuid,
    src_sem: Uuid,
) -> TestResult {
    let mock = MockServer::start().await;
    let active_ay = Uuid::new_v4();
    mount_candidates_mocks(
        &mock,
        active_ay,
        src_sem,
        json!([nullable_grade_classroom_json(
            cls_src_null,
            "NULL-A",
            Uuid::new_v4(),
            active_ay,
            None,
            None
        )]),
        None,
    )
    .await;

    let (status, body) = fetch_graduation_candidates(pool, &mock.uri()).await?;
    assert_eq!(status, StatusCode::OK);
    assert!(body["data"]["finalGradeName"].is_null());
    assert_eq!(body["data"]["students"], json!([]));
    Ok(())
}
