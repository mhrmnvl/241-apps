mod common;

use std::collections::HashSet;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use service_kit::identity::Identity;
use service_kit::time::jakarta_tz;
use sqlx::PgPool;
use student_service::modules::students::domain::{FamilyStatus, StudentSortKey, StudentStatus};
use student_service::modules::students::{
    StudentsApi, find_student_id_by_user, list_refs_by_ids, router,
};
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;
use wiremock::matchers::{method, path, query_param};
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
    Ok(router().with_state(state))
}

fn admin_identities() -> Arc<MockIdentityPort> {
    Arc::new(
        MockIdentityPort::new()
            .with_user(
                "admin-token",
                Uuid::new_v4(),
                &[
                    "students.read",
                    "students.create",
                    "students.update",
                    "students.delete",
                ],
            )
            .with_user("read-token", Uuid::new_v4(), &["students.read"])
            .with_user("empty-token", Uuid::new_v4(), &[]),
    )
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
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Ok((status, parsed))
}

async fn insert_student_row(
    pool: &PgPool,
    user_id: Uuid,
    nis: &str,
    nisn: &str,
    status: &str,
    grade_id: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status, grade_id) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(user_id)
    .bind(nis)
    .bind(nisn)
    .bind(status)
    .bind(grade_id)
    .fetch_one(pool)
    .await
}

async fn insert_enrollment_row(
    pool: &PgPool,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    status: &str,
    seconds_offset: i64,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status, enrolled_at) \
         VALUES ($1, $2, $3, $4, now() + ($5 * interval '1 second')) RETURNING id",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .bind(status)
    .bind(seconds_offset)
    .fetch_one(pool)
    .await
}

async fn insert_parent_link(
    pool: &PgPool,
    student_id: Uuid,
    name: &str,
    nik: &str,
    occupation_id: Uuid,
    relation: &str,
    is_primary: bool,
) -> Result<Uuid, sqlx::Error> {
    let parent_id: Uuid = sqlx::query_scalar(
        "INSERT INTO parents (name, nik, birth_place, birth_date, occupation_id) \
         VALUES ($1, $2, 'Bandung', DATE '1980-01-01', $3) RETURNING id",
    )
    .bind(name)
    .bind(nik)
    .bind(occupation_id)
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO student_parents (student_id, parent_id, relation, is_primary) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(student_id)
    .bind(parent_id)
    .bind(relation)
    .bind(is_primary)
    .execute(pool)
    .await?;
    Ok(parent_id)
}

fn sample_address_json() -> Value {
    json!({
        "street": "Jl. Pesantren No. 1",
        "rt": "01",
        "rw": "02",
        "village": "Cibaduyut",
        "district": "Bojongloa Kidul",
        "city": "Bandung",
        "province": "Jawa Barat",
        "country": "Indonesia",
        "postalCode": "40236"
    })
}

fn sample_parent_json(nik: &str, occupation_id: Uuid, relation: &str, is_primary: bool) -> Value {
    json!({
        "name": format!("Ortu {nik}"),
        "nik": nik,
        "birthPlace": "Bandung",
        "birthDate": "1980-05-10",
        "email": "ortu@example.com",
        "phone": "081234567890",
        "occupationId": occupation_id,
        "income": "BETWEEN_2M_3M",
        "relation": relation,
        "isPrimary": is_primary
    })
}

async fn mount_json_post(server: &MockServer, endpoint: &str, data: Value) {
    Mock::given(method("POST"))
        .and(path(endpoint))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": data })),
        )
        .mount(server)
        .await;
}

async fn mount_empty_lookups(server: &MockServer) {
    for endpoint in ["/profiles/by-ids", "/grades/by-ids", "/classrooms/by-ids"] {
        mount_json_post(server, endpoint, json!([])).await;
    }
}

async fn mount_active_semester(server: &MockServer, semester_id: Uuid, academic_year_id: Uuid) {
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": {
                "id": semester_id,
                "academicYearId": academic_year_id,
                "academicYearName": "2026/2027",
                "typeId": Uuid::new_v4(),
                "typeCode": "ODD", "typeName": "Ganjil",
                "isActive": true,
                "sequence": 1
            }
        })))
        .mount(server)
        .await;
}

async fn mount_classroom_detail(
    server: &MockServer,
    classroom_id: Uuid,
    grade_id: Uuid,
    academic_year_id: Uuid,
) {
    let room = json!({
        "id": classroom_id,
        "code": "7A",
        "name": "A",
        "gradeId": grade_id,
        "academicYearId": academic_year_id,
        "capacity": 32,
        "gradeLevel": 7,
        "gradeName": "Kelas 7"
    });
    mount_json_post(server, "/classrooms/by-ids", json!([room])).await;
}

#[sqlx::test(migrations = "./migrations")]
async fn create_student_hashes_argon2id_provisions_account_and_deprovisions_on_local_db_failure(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), admin_identities())?;
    let created_user_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": { "id": created_user_id }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    mount_active_semester(&server, semester_id, ay_id).await;
    mount_classroom_detail(&server, classroom_id, grade_id, ay_id).await;

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/students",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Ahmad   Fauzi",
            "nik": "3204010101100001",
            "gender": "MALE",
            "birthPlace": "Bandung",
            "birthDate": "2010-01-01",
            "gradeId": grade_id,
            "classroomId": classroom_id
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["userId"], json!(created_user_id));
    assert_eq!(body["data"]["status"], "ACTIVE");
    assert_eq!(body["data"]["gradeId"], json!(grade_id));

    verify_provision_request_and_enrollment(&pool, &server, classroom_id, semester_id).await?;
    verify_create_student_deprovision_on_db_failure(&pool, &server, &app, created_user_id).await
}

async fn verify_provision_request_and_enrollment(
    pool: &PgPool,
    server: &MockServer,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> TestResult {
    let requests = server.received_requests().await.ok_or("no mock requests")?;
    let post_req = requests
        .iter()
        .find(|r| r.method.as_str() == "POST" && r.url.path() == "/accounts")
        .ok_or("missing POST /accounts")?;
    let post_body: Value = serde_json::from_slice(&post_req.body)?;
    assert_eq!(post_body["roleCode"], "STUDENT");
    assert_eq!(post_body["username"], "ahmad.fauzi");
    let hash = post_body["passwordHash"].as_str().ok_or("missing hash")?;
    assert!(hash.starts_with("$argon2id$"));

    let enrolled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments WHERE classroom_id = $1 AND semester_id = $2",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(pool)
    .await?;
    assert_eq!(enrolled, 1);
    Ok(())
}

async fn verify_create_student_deprovision_on_db_failure(
    pool: &PgPool,
    server: &MockServer,
    app: &Router,
    colliding_user_id: Uuid,
) -> TestResult {
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": { "id": colliding_user_id }
        })))
        .mount(server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{colliding_user_id}/take-back")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(server)
        .await;

    let (status, _) = send_json(
        app,
        Method::POST,
        "/students",
        Some("admin-token"),
        None,
        Some(json!({
            "nis": "2026999",
            "nisn": "0099999999",
            "name": "Budi Santoso",
            "nik": "3204010101100002",
            "gender": "MALE",
            "birthPlace": "Bandung",
            "birthDate": "2010-02-02"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM students WHERE nis = '2026999'")
        .fetch_one(pool)
        .await?;
    assert_eq!(count, 0);
    server.verify().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_with_relations_creates_student_parents_atomically_and_compensates_on_duplicate_parent_nik(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), admin_identities())?;
    let user_ok = Uuid::new_v4();
    let occ_id = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": { "id": user_ok }
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    mount_json_post(
        &server,
        "/profiles/by-ids",
        json!([sample_profile_summary(user_ok, "Siti Aisyah")]),
    )
    .await;
    mount_empty_lookups(&server).await;

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/students/with-relations",
        Some("admin-token"),
        None,
        Some(json!({
            "nis": "2026101",
            "nisn": "0101111111",
            "name": "Siti Aisyah",
            "nik": "3204014504100011",
            "gender": "FEMALE",
            "birthPlace": "Bandung",
            "birthDate": "2010-04-05",
            "address": sample_address_json(),
            "parents": [
                sample_parent_json("3204010101800011", occ_id, "FATHER", true),
                sample_parent_json("3204010101800012", occ_id, "MOTHER", false)
            ]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["nis"], "2026101");
    assert_eq!(body["data"]["user"]["profile"]["name"], "Siti Aisyah");
    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM student_parents")
        .fetch_one(&pool)
        .await?;
    assert_eq!(links, 2);

    verify_with_relations_rollback_on_dup_nik(&pool, &server, &app, occ_id).await
}

async fn verify_with_relations_rollback_on_dup_nik(
    pool: &PgPool,
    server: &MockServer,
    app: &Router,
    occ_id: Uuid,
) -> TestResult {
    let user_fail = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": { "id": user_fail }
        })))
        .mount(server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{user_fail}/take-back")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(server)
        .await;

    let (status, _) = send_json(
        app,
        Method::POST,
        "/students/with-relations",
        Some("admin-token"),
        None,
        Some(json!({
            "nis": "2026102",
            "nisn": "0101111112",
            "name": "Rollback Student",
            "nik": "3204014504100012",
            "gender": "MALE",
            "birthPlace": "Bandung",
            "birthDate": "2010-04-06",
            "parents": [
                sample_parent_json("3204010101800099", occ_id, "FATHER", true),
                sample_parent_json("3204010101800011", occ_id, "MOTHER", false)
            ]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_rollback_clean(pool, server).await
}

async fn assert_rollback_clean(pool: &PgPool, server: &MockServer) -> TestResult {
    let student_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM students WHERE nis = '2026102'")
            .fetch_one(pool)
            .await?;
    let rolled_back_parent: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM parents WHERE nik = '3204010101800099'")
            .fetch_one(pool)
            .await?;
    assert_eq!(student_count, 0);
    assert_eq!(rolled_back_parent, 0);
    server.verify().await;
    Ok(())
}

async fn mount_enroll_identity_mocks(server: &MockServer, user_id: Uuid) {
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}/profile")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": {
                "id": Uuid::new_v4(),
                "userId": user_id,
                "name": "PPDB Siswa",
                "nik": "3204014504100055",
                "gender": "FEMALE",
                "birthPlace": "Bandung",
                "birthDate": "2010-04-05"
            }
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/accounts/{user_id}/roles")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": {} })),
        )
        .mount(server)
        .await;
}

fn enroll_payload(
    user_id: Uuid,
    nis: &str,
    nisn: &str,
    grade_id: Uuid,
    classroom_id: Option<Uuid>,
    occ_id: Uuid,
    with_address: bool,
) -> Value {
    let mut payload = json!({
        "applicationId": Uuid::new_v4(),
        "userId": user_id,
        "nis": nis,
        "nisn": nisn,
        "gradeId": grade_id,
        "profile": {
            "name": "PPDB Siswa",
            "nik": "3204014504100055",
            "gender": "FEMALE",
            "birthPlace": "Bandung",
            "birthDate": "2010-04-05",
            "email": "ppdb@example.com",
            "phone": "081299990000"
        },
        "parents": [sample_parent_json("3204010101800055", occ_id, "FATHER", true)],
        "childOrder": 2,
        "siblingCount": 3,
        "previousSchoolName": "SDN 01 Bandung",
        "previousSchoolNpsn": "20200001",
        "previousSchoolAddress": "Jl. Merdeka No. 2"
    });
    if let Some(cid) = classroom_id {
        payload["classroomId"] = json!(cid);
    }
    if with_address {
        payload["address"] = sample_address_json();
    }
    payload
}

#[sqlx::test(migrations = "./migrations")]
async fn enroll_calls_post_addresses_before_local_commit_and_handles_concurrent_user_id_race_idempotently(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), admin_identities())?;
    let user_a = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let occ_id = Uuid::new_v4();

    mount_active_semester(&server, Uuid::new_v4(), Uuid::new_v4()).await;
    mount_classroom_detail(&server, classroom_id, grade_id, Uuid::new_v4()).await;
    mount_enroll_identity_mocks(&server, user_a).await;
    Mock::given(method("POST"))
        .and(path("/addresses"))
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/addresses"))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(json!({ "statusCode": 201, "data": {} })),
        )
        .mount(&server)
        .await;

    let payload_a = enroll_payload(
        user_a,
        "2026501",
        "0105000001",
        grade_id,
        Some(classroom_id),
        occ_id,
        true,
    );
    let (status_fail, _) = send_json(
        &app,
        Method::POST,
        "/students/enroll",
        Some("admin-token"),
        None,
        Some(payload_a.clone()),
    )
    .await?;
    assert_eq!(status_fail, StatusCode::SERVICE_UNAVAILABLE);
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM students WHERE user_id = $1")
        .bind(user_a)
        .fetch_one(&pool)
        .await?;
    assert_eq!(count, 0);

    verify_enroll_retry_and_idempotency(&pool, &app, user_a, grade_id, payload_a).await?;
    verify_enroll_concurrent_race(&pool, &server, &app, grade_id, occ_id).await
}

async fn verify_enroll_retry_and_idempotency(
    pool: &PgPool,
    app: &Router,
    user_a: Uuid,
    grade_id: Uuid,
    payload_a: Value,
) -> TestResult {
    let (status_ok, body_ok) = send_json(
        app,
        Method::POST,
        "/students/enroll",
        Some("admin-token"),
        None,
        Some(payload_a.clone()),
    )
    .await?;
    assert_eq!(status_ok, StatusCode::CREATED);
    assert_eq!(body_ok["data"]["alreadyEnrolled"], false);
    assert_eq!(body_ok["data"]["parentsLinked"], 1);
    assert_eq!(body_ok["data"]["enrollmentCreated"], true);

    let today_jakarta = service_kit::time::today_jakarta(&jakarta_tz());
    let (admitted_at, admitted_grade): (Option<jiff_sqlx::Date>, Option<Uuid>) =
        sqlx::query_as("SELECT admitted_at, admitted_grade_id FROM students WHERE user_id = $1")
            .bind(user_a)
            .fetch_one(pool)
            .await?;
    assert_eq!(
        admitted_at.map(jiff_sqlx::Date::to_jiff),
        Some(today_jakarta)
    );
    assert_eq!(admitted_grade, Some(grade_id));

    let (status_repeat, body_repeat) = send_json(
        app,
        Method::POST,
        "/students/enroll",
        Some("admin-token"),
        None,
        Some(payload_a),
    )
    .await?;
    assert_eq!(status_repeat, StatusCode::CREATED);
    assert_eq!(body_repeat["data"]["alreadyEnrolled"], true);
    assert_eq!(
        body_repeat["data"]["studentId"],
        body_ok["data"]["studentId"]
    );
    Ok(())
}

async fn verify_enroll_concurrent_race(
    pool: &PgPool,
    server: &MockServer,
    app: &Router,
    grade_id: Uuid,
    occ_id: Uuid,
) -> TestResult {
    let user_race = Uuid::new_v4();
    mount_enroll_identity_mocks(server, user_race).await;
    let payload_race = enroll_payload(
        user_race,
        "2026502",
        "0105000002",
        grade_id,
        None,
        occ_id,
        false,
    );
    let (r1, r2) = tokio::join!(
        send_json(
            app,
            Method::POST,
            "/students/enroll",
            Some("admin-token"),
            None,
            Some(payload_race.clone()),
        ),
        send_json(
            app,
            Method::POST,
            "/students/enroll",
            Some("admin-token"),
            None,
            Some(payload_race),
        )
    );
    let (s1, b1) = r1?;
    let (s2, b2) = r2?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(s2, StatusCode::CREATED);
    assert_eq!(b1["data"]["studentId"], b2["data"]["studentId"]);
    let flags = [
        b1["data"]["alreadyEnrolled"].as_bool(),
        b2["data"]["alreadyEnrolled"].as_bool(),
    ];
    assert!(flags.contains(&Some(false)) && flags.contains(&Some(true)));

    let reused_parents: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM parents WHERE nik = '3204010101800055'")
            .fetch_one(pool)
            .await?;
    assert_eq!(reused_parents, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enroll_rejects_missing_active_semester_before_calling_identity(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool, &server.uri(), admin_identities())?;
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": null })),
        )
        .mount(&server)
        .await;
    let user_id = Uuid::new_v4();
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}/profile")))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let payload = enroll_payload(
        user_id,
        "2026599",
        "0105000099",
        Uuid::new_v4(),
        Some(Uuid::new_v4()),
        Uuid::new_v4(),
        true,
    );
    let (status, _) = send_json(
        &app,
        Method::POST,
        "/students/enroll",
        Some("admin-token"),
        None,
        Some(payload),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    server.verify().await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_student_clears_nullable_personal_data_and_toggle_active_omits_password_hash(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), admin_identities())?;
    let user_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let student_id = insert_student_row(
        &pool,
        user_id,
        "2026201",
        "0202000001",
        "ACTIVE",
        Some(grade_id),
    )
    .await?;
    insert_student_row(
        &pool,
        Uuid::new_v4(),
        "2026202",
        "0202000002",
        "ACTIVE",
        None,
    )
    .await?;
    mount_empty_lookups(&server).await;

    verify_patch_set_and_clear(&app, student_id, grade_id).await?;
    verify_toggle_active(&server, &app, student_id, user_id).await?;
    verify_soft_delete(&pool, &server, &app, student_id, user_id).await
}

async fn verify_patch_set_and_clear(app: &Router, student_id: Uuid, grade_id: Uuid) -> TestResult {
    let (status, body) = send_json(
        app,
        Method::PATCH,
        &format!("/students/{student_id}"),
        Some("admin-token"),
        None,
        Some(json!({
            "status": "TRANSFERRED",
            "childOrder": 2,
            "siblingCount": 4,
            "familyStatus": "STEP",
            "previousSchoolName": "MI Al-Huda",
            "previousSchoolNpsn": "20209999",
            "previousSchoolAddress": "Jl. Raya 10",
            "admittedAt": "2026-07-13T03:00:00Z",
            "admittedGradeId": grade_id
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["familyStatus"], "STEP");
    assert_eq!(body["data"]["admittedAt"], "2026-07-13");
    verify_patch_clear_and_conflict(app, student_id).await
}

async fn verify_patch_clear_and_conflict(app: &Router, student_id: Uuid) -> TestResult {
    let (status_clear, body_clear) = send_json(
        app,
        Method::PATCH,
        &format!("/students/{student_id}"),
        Some("admin-token"),
        None,
        Some(json!({
            "gradeId": null,
            "childOrder": null,
            "siblingCount": null,
            "familyStatus": null,
            "previousSchoolName": null,
            "previousSchoolNpsn": null,
            "previousSchoolAddress": null,
            "admittedAt": null,
            "admittedGradeId": null
        })),
    )
    .await?;
    assert_eq!(status_clear, StatusCode::OK);
    assert!(body_clear["data"]["gradeId"].is_null());
    assert!(body_clear["data"]["childOrder"].is_null());
    assert!(body_clear["data"]["familyStatus"].is_null());
    assert!(body_clear["data"]["admittedAt"].is_null());
    assert_eq!(body_clear["data"]["status"], "TRANSFERRED");

    let (dup_status, _) = send_json(
        app,
        Method::PATCH,
        &format!("/students/{student_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "nis": "2026202" })),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);
    Ok(())
}

async fn verify_toggle_active(
    server: &MockServer,
    app: &Router,
    student_id: Uuid,
    user_id: Uuid,
) -> TestResult {
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": {
                "id": user_id,
                "username": "2026201",
                "passwordHash": "$argon2id$must-not-leak",
                "isActive": false,
                "lastLoginAt": null,
                "createdAt": "2026-07-01T00:00:00Z",
                "updatedAt": "2026-07-02T00:00:00Z"
            }
        })))
        .mount(server)
        .await;
    let (status, body) = send_json(
        app,
        Method::PATCH,
        &format!("/students/{student_id}/toggle-active?isActive=false"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["isActive"], false);
    assert!(body["data"].get("passwordHash").is_none());

    let (missing_q, _) = send_json(
        app,
        Method::PATCH,
        &format!("/students/{student_id}/toggle-active"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(missing_q, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn verify_soft_delete(
    pool: &PgPool,
    server: &MockServer,
    app: &Router,
    student_id: Uuid,
    user_id: Uuid,
) -> TestResult {
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{user_id}")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(server)
        .await;
    let (del_status, _) = send_json(
        app,
        Method::DELETE,
        &format!("/students/{student_id}"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);
    let (get_status, _) = send_json(
        app,
        Method::GET,
        &format!("/students/{student_id}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(get_status, StatusCode::NOT_FOUND);
    let deleted_at: Option<jiff_sqlx::Timestamp> =
        sqlx::query_scalar("SELECT deleted_at FROM students WHERE id = $1")
            .bind(student_id)
            .fetch_one(pool)
            .await?;
    assert!(deleted_at.is_some());
    server.verify().await;
    Ok(())
}

struct SeededSortSet {
    ids: Vec<Uuid>,
    classroom_a: Uuid,
    semester_id: Uuid,
}

fn build_profile(
    user_id: Uuid,
    name: &str,
    username: &str,
    gender: &str,
    is_active: bool,
) -> Value {
    let mut profile = sample_profile_summary(user_id, name);
    username.clone_into(&mut profile.username);
    gender.clone_into(&mut profile.gender);
    profile.is_active = is_active;
    json!(profile)
}

async fn seed_sort_students(
    pool: &PgPool,
    server: &MockServer,
) -> Result<SeededSortSet, Box<dyn std::error::Error>> {
    let grade_7 = Uuid::new_v4();
    let grade_8 = Uuid::new_v4();
    let cls_a = Uuid::new_v4();
    let cls_b = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let (u1, u2, u3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    let s1 = insert_student_row(pool, u1, "10", "100", "ACTIVE", Some(grade_8)).await?;
    let s2 = insert_student_row(pool, u2, "9", "200", "ACTIVE", Some(grade_7)).await?;
    let s3 = insert_student_row(pool, u3, "11", "300", "GRADUATED", Some(grade_7)).await?;
    insert_enrollment_row(pool, s1, cls_b, sem_id, "ACTIVE", 0).await?;
    insert_enrollment_row(pool, s2, cls_a, sem_id, "ACTIVE", 0).await?;

    mount_json_post(
        server,
        "/profiles/by-ids",
        json!([
            build_profile(u1, "Ali", "id-b", "MALE", false),
            build_profile(u2, "Ali", "id-a", "FEMALE", true),
            build_profile(u3, "Zara", "id-c", "FEMALE", true)
        ]),
    )
    .await;
    mount_json_post(
        server,
        "/grades/by-ids",
        json!([
            { "id": grade_7, "level": 7, "name": "Kelas 7" },
            { "id": grade_8, "level": 8, "name": "Kelas 8" }
        ]),
    )
    .await;
    mount_json_post(
        server,
        "/classrooms/by-ids",
        json!([
            { "id": cls_a, "code": "7-A", "name": "A", "gradeId": grade_7, "academicYearId": Uuid::new_v4(), "capacity": 30 },
            { "id": cls_b, "code": "8-B", "name": "B", "gradeId": grade_8, "academicYearId": Uuid::new_v4(), "capacity": 30 }
        ]),
    )
    .await;

    Ok(SeededSortSet {
        ids: vec![s1, s2, s3],
        classroom_a: cls_a,
        semester_id: sem_id,
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn list_students_sorts_all_8_keys_with_id_tie_breaker_and_get_by_id_uses_permission_only(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let student_role_reader = Identity {
        user_id: Uuid::new_v4().to_string(),
        username: "reader".to_owned(),
        session_id: "sess-1".to_owned(),
        roles: vec!["STUDENT".to_owned()],
        permissions: vec!["students.read".to_owned()],
    };
    let identity = Arc::new(
        MockIdentityPort::new()
            .with_identity("student-role-reader", student_role_reader)
            .with_user("no-perm", Uuid::new_v4(), &[]),
    );
    let app = build_app(pool.clone(), &server.uri(), identity)?;
    let seeded = seed_sort_students(&pool, &server).await?;

    let (status, body) = send_json(
        &app,
        Method::GET,
        "/students?limit=100",
        Some("student-role-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["meta"]["limit"], 100);
    assert_eq!(body["data"][0]["id"], json!(seeded.ids[1]));
    assert_eq!(body["data"][1]["id"], json!(seeded.ids[2]));
    assert_eq!(body["data"][2]["id"], json!(seeded.ids[0]));

    verify_all_8_sort_keys(&app, &seeded).await?;
    verify_filters_and_get_by_id_permissions(&app, &seeded).await
}

async fn verify_all_8_sort_keys(app: &Router, seeded: &SeededSortSet) -> TestResult {
    let mut ali_tie = [seeded.ids[0], seeded.ids[1]];
    ali_tie.sort();

    let (_, by_name_desc) = send_json(
        app,
        Method::GET,
        "/students?sortBy=name&sortOrder=desc",
        Some("student-role-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(by_name_desc["data"][0]["id"], json!(seeded.ids[2]));
    assert_eq!(by_name_desc["data"][1]["id"], json!(ali_tie[0]));
    assert_eq!(by_name_desc["data"][2]["id"], json!(ali_tie[1]));

    let expected_first = [
        ("nis", seeded.ids[1]),
        ("nisn", seeded.ids[0]),
        ("name", ali_tie[0]),
        ("username", seeded.ids[1]),
        ("gender", seeded.ids[1].min(seeded.ids[2])),
        ("grade", seeded.ids[1].min(seeded.ids[2])),
        ("classroom", seeded.ids[2]),
        ("status", seeded.ids[1].min(seeded.ids[2])),
    ];
    for (key, first_id) in expected_first {
        let (st, res) = send_json(
            app,
            Method::GET,
            &format!("/students?sortBy={key}&sortOrder=asc"),
            Some("student-role-reader"),
            None,
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(res["data"][0]["id"], json!(first_id));
    }
    Ok(())
}

async fn verify_filters_and_get_by_id_permissions(
    app: &Router,
    seeded: &SeededSortSet,
) -> TestResult {
    let (_, filtered) = send_json(
        app,
        Method::GET,
        &format!(
            "/students?semesterId={}&classroomId={}&isActive=true&search=ali",
            seeded.semester_id, seeded.classroom_a
        ),
        Some("student-role-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(filtered["meta"]["total"], 1);
    assert_eq!(filtered["data"][0]["id"], json!(seeded.ids[1]));

    let (get_ok, get_body) = send_json(
        app,
        Method::GET,
        &format!("/students/{}", seeded.ids[0]),
        Some("student-role-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(get_ok, StatusCode::OK);
    assert_eq!(get_body["data"]["id"], json!(seeded.ids[0]));

    let (get_forbidden, _) = send_json(
        app,
        Method::GET,
        &format!("/students/{}", seeded.ids[0]),
        Some("no-perm"),
        None,
        None,
    )
    .await?;
    assert_eq!(get_forbidden, StatusCode::FORBIDDEN);
    Ok(())
}

async fn mount_my_classroom_context(
    server: &MockServer,
    classroom_id: Uuid,
    semester_id: Uuid,
    grade_id: Uuid,
    ay_id: Uuid,
) {
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/{classroom_id}/context")))
        .and(query_param("semesterId", semester_id.to_string()))
        .and(query_param("subjectLimit", "60"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": {
                "classroom": {
                    "id": classroom_id,
                    "code": "7-A",
                    "name": "A",
                    "displayName": "Kelas 7 A",
                    "gradeId": grade_id,
                    "academicYearId": ay_id,
                    "capacity": 32
                },
                "structure": null,
                "supervisor": null,
                "subjects": []
            }
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/{semester_id}/context")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": {
                "id": semester_id,
                "academicYearId": ay_id,
                "academicYearName": "2026/2027",
                "typeId": Uuid::new_v4(),
                "typeCode": "ODD", "typeName": "Ganjil",
                "isActive": true,
                "sequence": 1
            }
        })))
        .mount(server)
        .await;
}

async fn mount_my_classroom_batches(
    server: &MockServer,
    classroom_id: Uuid,
    semester_id: Uuid,
    grade_id: Uuid,
    ay_id: Uuid,
    profiles: Value,
) {
    mount_json_post(server, "/profiles/by-ids", profiles).await;
    mount_json_post(
        server,
        "/classrooms/by-ids",
        json!([{
            "id": classroom_id,
            "code": "7-A",
            "name": "A",
            "gradeId": grade_id,
            "academicYearId": ay_id,
            "capacity": 32,
            "gradeLevel": 7,
            "gradeName": "Kelas 7"
        }]),
    )
    .await;
    mount_json_post(
        server,
        "/semesters/by-ids",
        json!([{
            "id": semester_id,
            "academicYearId": ay_id,
            "academicYearName": "2026/2027",
            "typeId": Uuid::new_v4(),
            "typeCode": "ODD", "typeName": "Ganjil",
            "isActive": true,
            "sequence": 1
        }]),
    )
    .await;
    mount_json_post(server, "/grades/by-ids", json!([])).await;
}

#[sqlx::test(migrations = "./migrations")]
async fn me_and_me_classroom_scope_strictly_to_authenticated_user_and_return_null_when_unenrolled(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let (enrolled_user, unenrolled_user, ghost_user, classmate_user) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let identity = Arc::new(
        MockIdentityPort::new()
            .with_user(
                "me-enrolled",
                enrolled_user,
                &["students.read-own", "classrooms.read-own"],
            )
            .with_user(
                "me-unenrolled",
                unenrolled_user,
                &["students.read-own", "classrooms.read-own"],
            )
            .with_user(
                "me-ghost",
                ghost_user,
                &["students.read-own", "classrooms.read-own"],
            )
            .with_user("no-own-perm", enrolled_user, &[]),
    );
    let app = build_app(pool.clone(), &server.uri(), identity)?;

    let s_enrolled =
        insert_student_row(&pool, enrolled_user, "301", "3001", "ACTIVE", None).await?;
    let s_mate = insert_student_row(&pool, classmate_user, "302", "3002", "ACTIVE", None).await?;
    insert_student_row(&pool, unenrolled_user, "303", "3003", "ACTIVE", None).await?;
    let (classroom_id, semester_id, grade_id, ay_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    insert_enrollment_row(&pool, s_enrolled, classroom_id, semester_id, "ACTIVE", 1).await?;
    insert_enrollment_row(&pool, s_mate, classroom_id, semester_id, "ACTIVE", 2).await?;

    mount_my_classroom_context(&server, classroom_id, semester_id, grade_id, ay_id).await;
    mount_my_classroom_batches(
        &server,
        classroom_id,
        semester_id,
        grade_id,
        ay_id,
        json!([
            sample_profile_summary(enrolled_user, "Own Student"),
            sample_profile_summary(classmate_user, "Classmate")
        ]),
    )
    .await;

    verify_me_and_classroom_responses(&app, s_enrolled, classroom_id, semester_id).await
}

async fn verify_me_and_classroom_responses(
    app: &Router,
    s_enrolled: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> TestResult {
    verify_me_responses(app, s_enrolled).await?;
    verify_my_classroom_responses(app, classroom_id, semester_id).await
}

async fn verify_me_responses(app: &Router, s_enrolled: Uuid) -> TestResult {
    let (me_status, me_body) = send_json(
        app,
        Method::GET,
        "/students/me",
        Some("me-enrolled"),
        None,
        None,
    )
    .await?;
    assert_eq!(me_status, StatusCode::OK);
    assert_eq!(me_body["data"]["id"], json!(s_enrolled));
    assert_eq!(me_body["data"]["personal"]["birthPlace"], "Bandung");

    let (ghost_me, _) = send_json(
        app,
        Method::GET,
        "/students/me",
        Some("me-ghost"),
        None,
        None,
    )
    .await?;
    assert_eq!(ghost_me, StatusCode::NOT_FOUND);
    let (forbidden_me, _) = send_json(
        app,
        Method::GET,
        "/students/me",
        Some("no-own-perm"),
        None,
        None,
    )
    .await?;
    assert_eq!(forbidden_me, StatusCode::FORBIDDEN);
    Ok(())
}

async fn verify_my_classroom_responses(
    app: &Router,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> TestResult {
    for token in ["me-unenrolled", "me-ghost"] {
        let (st, body) = send_json(
            app,
            Method::GET,
            "/students/me/classroom",
            Some(token),
            None,
            None,
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert!(body["data"].is_null());
    }
    let (cls_ok_status, cls_ok) = send_json(
        app,
        Method::GET,
        "/students/me/classroom",
        Some("me-enrolled"),
        None,
        None,
    )
    .await?;
    assert_eq!(cls_ok_status, StatusCode::OK);
    assert_eq!(cls_ok["data"]["classroom"]["id"], json!(classroom_id));
    assert_eq!(cls_ok["data"]["semester"]["id"], json!(semester_id));
    assert_eq!(
        cls_ok["data"]["classmates"].as_array().map(Vec::len),
        Some(2)
    );
    Ok(())
}

struct InternalSeed {
    s_active: Uuid,
    u_active: Uuid,
    s_grad: Uuid,
    s_step: Uuid,
    cls_latest: Uuid,
    grade_id: Uuid,
}

async fn seed_internal_rows(
    pool: &PgPool,
    grade_id: Uuid,
    occ_ids: (Uuid, Uuid, Uuid),
) -> Result<(InternalSeed, (Uuid, Uuid, Uuid)), sqlx::Error> {
    let (u_active, u_grad, u_step) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let s_active =
        insert_student_row(pool, u_active, "241001", "001001", "ACTIVE", Some(grade_id)).await?;
    let s_grad = insert_student_row(
        pool,
        u_grad,
        "241002",
        "001002",
        "GRADUATED",
        Some(grade_id),
    )
    .await?;
    let s_step =
        insert_student_row(pool, u_step, "241003", "001003", "ACTIVE", Some(grade_id)).await?;
    seed_internal_personal_data(pool, (s_active, s_step, s_grad), grade_id).await?;
    seed_internal_parents(pool, (s_active, s_step), occ_ids).await?;

    let cls_latest = Uuid::new_v4();
    insert_enrollment_row(
        pool,
        s_active,
        Uuid::new_v4(),
        Uuid::new_v4(),
        "ACTIVE",
        -100,
    )
    .await?;
    insert_enrollment_row(pool, s_active, cls_latest, Uuid::new_v4(), "ACTIVE", 100).await?;

    Ok((
        InternalSeed {
            s_active,
            u_active,
            s_grad,
            s_step,
            cls_latest,
            grade_id,
        },
        (u_active, u_grad, u_step),
    ))
}

async fn seed_internal_personal_data(
    pool: &PgPool,
    students: (Uuid, Uuid, Uuid),
    grade_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE students SET child_order = 1, family_status = 'BIOLOGICAL', \
         previous_school_name = 'SD 1', admitted_at = DATE '2025-07-14', admitted_grade_id = $2 \
         WHERE id = $1",
    )
    .bind(students.0)
    .bind(grade_id)
    .execute(pool)
    .await?;
    sqlx::query("UPDATE students SET family_status = 'STEP' WHERE id = $1")
        .bind(students.1)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE students SET family_status = 'ADOPTED' WHERE id = $1")
        .bind(students.2)
        .execute(pool)
        .await?;
    Ok(())
}

async fn seed_internal_parents(
    pool: &PgPool,
    students: (Uuid, Uuid),
    occ_ids: (Uuid, Uuid, Uuid),
) -> Result<(), sqlx::Error> {
    let links = [
        (
            students.0,
            "Pak Ahmad",
            "3204010101700001",
            occ_ids.0,
            "FATHER",
            true,
        ),
        (
            students.0,
            "Bu Siti",
            "3204010101700002",
            occ_ids.1,
            "MOTHER",
            false,
        ),
        (
            students.1,
            "Wali Paman",
            "3204010101700003",
            occ_ids.2,
            "GUARDIAN",
            false,
        ),
    ];
    for (sid, name, nik, occ, rel, primary) in links {
        insert_parent_link(pool, sid, name, nik, occ, rel, primary).await?;
    }
    Ok(())
}

async fn mount_internal_mocks(
    server: &MockServer,
    grade_id: Uuid,
    users: (Uuid, Uuid, Uuid),
    occ_ids: (Uuid, Uuid, Uuid),
) {
    mount_json_post(
        server,
        "/profiles/by-ids",
        json!([
            sample_profile_summary(users.0, "Fauzan Hakim"),
            sample_profile_summary(users.1, "Zahra Alumni"),
            sample_profile_summary(users.2, "Rafi Siswa")
        ]),
    )
    .await;
    mount_json_post(
        server,
        "/grades/by-ids",
        json!([{ "id": grade_id, "level": 7, "name": "Kelas 7" }]),
    )
    .await;
    mount_json_post(
        server,
        "/occupations/by-ids",
        json!([
            { "id": occ_ids.0, "name": "Guru", "isActive": true },
            { "id": occ_ids.1, "name": "Ibu Rumah Tangga", "isActive": true },
            { "id": occ_ids.2, "name": "Wiraswasta", "isActive": true }
        ]),
    )
    .await;
    mount_json_post(server, "/classrooms/by-ids", json!([])).await;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConsumerByUserWire {
    student_id: Option<Uuid>,
    status: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConsumerDirectoryWire {
    id: Uuid,
    user_id: Uuid,
    nis: String,
    nisn: String,
    active_classroom_id: Option<Uuid>,
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_endpoints_match_library_counseling_correspondence_wire_contracts(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), admin_identities())?;
    let grade_id = Uuid::new_v4();
    let occ_ids = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (seeded, users) = seed_internal_rows(&pool, grade_id, occ_ids).await?;
    mount_internal_mocks(&server, grade_id, users, occ_ids).await;

    verify_by_user_wire(&app, &seeded).await?;
    verify_directory_wire(&app, &seeded).await?;
    verify_internal_search_and_by_ids(&app, &seeded).await?;
    verify_personal_data_and_summary(&app, &seeded).await
}

async fn verify_by_user_wire(app: &Router, seeded: &InternalSeed) -> TestResult {
    let (unauth, _) = send_json(
        app,
        Method::GET,
        "/students/public-summary",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (st_hit, by_user) = send_json(
        app,
        Method::GET,
        &format!("/students/by-user/{}", seeded.u_active),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_hit, StatusCode::OK);
    let wire: ConsumerByUserWire = serde_json::from_value(by_user["data"].clone())?;
    assert_eq!(wire.student_id, Some(seeded.s_active));
    assert_eq!(wire.status.as_deref(), Some("ACTIVE"));

    let (st_miss, by_user_miss) = send_json(
        app,
        Method::GET,
        &format!("/students/by-user/{}", Uuid::new_v4()),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_miss, StatusCode::OK);
    let miss_wire: ConsumerByUserWire = serde_json::from_value(by_user_miss["data"].clone())?;
    assert_eq!(miss_wire.student_id, None);
    assert_eq!(miss_wire.status, None);
    Ok(())
}

async fn verify_directory_wire(app: &Router, seeded: &InternalSeed) -> TestResult {
    let (st_dir, dir_active) = send_json(
        app,
        Method::GET,
        "/students/directory?status=ACTIVE",
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_dir, StatusCode::OK);
    let rows: Vec<ConsumerDirectoryWire> = serde_json::from_value(dir_active["data"].clone())?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, seeded.s_active);
    assert_eq!(rows[0].user_id, seeded.u_active);
    assert_eq!(rows[0].nis, "241001");
    assert_eq!(rows[0].nisn, "001001");
    assert_eq!(rows[0].active_classroom_id, Some(seeded.cls_latest));

    let (st_empty, dir_all) = send_json(
        app,
        Method::GET,
        "/students/directory?status=",
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(dir_all["data"].as_array().map(Vec::len), Some(3));

    let (st_bad, _) = send_json(
        app,
        Method::GET,
        "/students/directory?status=UNKNOWN",
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn verify_internal_search_and_by_ids(app: &Router, seeded: &InternalSeed) -> TestResult {
    let (st_search, found) = send_json(
        app,
        Method::GET,
        &format!(
            "/students/options?search=fauzan&gradeId={}&limit=99",
            seeded.grade_id
        ),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_search, StatusCode::OK);
    assert_eq!(found["data"][0]["id"], json!(seeded.s_active));
    assert_eq!(found["data"][0]["gradeName"], "Kelas 7");
    assert_eq!(found["data"][0]["name"], "Fauzan Hakim");

    let (st_ids, refs) = send_json(
        app,
        Method::POST,
        "/students/by-ids",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "ids": [seeded.s_active, Uuid::new_v4()] })),
    )
    .await?;
    assert_eq!(st_ids, StatusCode::OK);
    let rows: Vec<ConsumerDirectoryWire> = serde_json::from_value(refs["data"].clone())?;
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].id, &*rows[0].nisn), (seeded.s_active, "001001"));
    assert_eq!(rows[0].active_classroom_id, Some(seeded.cls_latest));

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (st_over, _) = send_json(
        app,
        Method::POST,
        "/students/by-ids",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "ids": too_many })),
    )
    .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn verify_personal_data_and_summary(app: &Router, seeded: &InternalSeed) -> TestResult {
    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (st_over_bio, _) = send_json(
        app,
        Method::POST,
        "/students/personal-data/by-ids",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "ids": too_many })),
    )
    .await?;
    assert_eq!(st_over_bio, StatusCode::BAD_REQUEST);

    let (st_bio, bio) = send_json(
        app,
        Method::POST,
        "/students/personal-data/by-ids",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "ids": [seeded.s_active, seeded.s_step, seeded.s_grad] })),
    )
    .await?;
    assert_eq!(st_bio, StatusCode::OK);
    let rows = bio["data"]
        .as_array()
        .ok_or("missing personal_data array")?;
    assert_personal_data_entries(rows, seeded)?;

    let (st_sum, sum) = send_json(
        app,
        Method::GET,
        "/students/public-summary",
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_sum, StatusCode::OK);
    assert_eq!(sum["data"]["activeStudentCount"], 2);
    assert_eq!(sum["data"]["graduatedStudentCount"], 1);
    Ok(())
}

fn assert_personal_data_entries(rows: &[Value], seeded: &InternalSeed) -> TestResult {
    let find_row = |id: Uuid| -> Result<&Value, Box<dyn std::error::Error>> {
        rows.iter()
            .find(|r| r["id"] == json!(id))
            .ok_or_else(|| format!("missing personal_data for {id}").into())
    };
    let active_bio = find_row(seeded.s_active)?;
    assert_eq!(active_bio["familyStatus"], "Anak Kandung");
    assert_eq!(active_bio["admittedAt"], "2025-07-14");
    assert_eq!(active_bio["admittedGradeName"], "Kelas 7");
    assert_eq!(active_bio["father"]["occupation"], "Guru");
    assert_eq!(active_bio["mother"]["name"], "Bu Siti");
    assert_eq!(active_bio["guardian"]["name"], "Pak Ahmad");

    let step_bio = find_row(seeded.s_step)?;
    assert_eq!(step_bio["familyStatus"], "Anak Tiri");
    assert_eq!(step_bio["guardian"]["name"], "Wali Paman");
    assert_eq!(step_bio["guardian"]["occupation"], "Wiraswasta");

    let grad_bio = find_row(seeded.s_grad)?;
    assert_eq!(grad_bio["familyStatus"], "Anak Angkat");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cross_module_helpers_and_openapi_register_all_22_operations(pool: PgPool) -> TestResult {
    let user_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let student_id =
        insert_student_row(&pool, user_id, "241900", "009900", "ACTIVE", Some(grade_id)).await?;

    assert_eq!(
        find_student_id_by_user(&pool, user_id).await?,
        Some(student_id)
    );
    assert_eq!(find_student_id_by_user(&pool, Uuid::new_v4()).await?, None);

    let refs = list_refs_by_ids(&pool, &[student_id, Uuid::new_v4()]).await?;
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].id, student_id);
    assert_eq!(refs[0].user_id, user_id);
    assert_eq!(refs[0].nis, "241900");
    assert_eq!(refs[0].grade_id, Some(grade_id));

    assert_eq!(StudentStatus::Active.as_str(), "ACTIVE");
    assert_eq!(FamilyStatus::Biological.indonesian_label(), "Anak Kandung");
    assert_eq!(StudentSortKey::Nis.as_str(), "nis");

    let doc = StudentsApi::openapi();
    let paths: HashSet<String> = doc.paths.paths.keys().cloned().collect();
    for expected in [
        "/students",
        "/students/options",
        "/students/me",
        "/students/me/classroom",
        "/students/with-relations",
        "/students/enroll",
        "/students/export",
        "/students/import-template",
        "/students/bulk-import",
        "/students/bulk-import/resolve",
        "/students/{id}",
        "/students/{id}/toggle-active",
        "/students/public-summary",
        "/students/directory",
        "/students/by-ids",
        "/students/personal-data/by-ids",
        "/students/by-user/{userId}",
    ] {
        assert!(paths.contains(expected), "missing OpenAPI path {expected}");
    }
    let op_count: usize = doc
        .paths
        .paths
        .values()
        .map(|item| {
            [
                item.get.is_some(),
                item.post.is_some(),
                item.put.is_some(),
                item.patch.is_some(),
                item.delete.is_some(),
            ]
            .into_iter()
            .filter(|present| *present)
            .count()
        })
        .sum();
    assert_eq!(op_count, 22);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enroll_repeated_concurrent_same_user_race_always_returns_201_and_distinct_user_gets_409(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), admin_identities())?;
    let grade_id = Uuid::new_v4();
    let occ_id = Uuid::new_v4();
    let mut last_nis = String::new();

    for round in 0..8 {
        let user_id = Uuid::new_v4();
        let nis = format!("20269{round:02}");
        let nisn = format!("01090000{round:02}");
        last_nis.clone_from(&nis);
        mount_enroll_identity_mocks(&server, user_id).await;
        let payload = enroll_payload(user_id, &nis, &nisn, grade_id, None, occ_id, false);
        assert_concurrent_enroll_round(&app, &payload).await?;
    }

    let other_user = Uuid::new_v4();
    mount_enroll_identity_mocks(&server, other_user).await;
    let conflict_payload = enroll_payload(
        other_user,
        &last_nis,
        "0109999999",
        grade_id,
        None,
        occ_id,
        false,
    );
    let (conflict_status, conflict_body) = send_json(
        &app,
        Method::POST,
        "/students/enroll",
        Some("admin-token"),
        None,
        Some(conflict_payload),
    )
    .await?;
    assert_eq!(conflict_status, StatusCode::CONFLICT);
    assert_eq!(conflict_body["code"], "STUDENT_NIS_EXISTS");
    Ok(())
}

async fn assert_concurrent_enroll_round(app: &Router, payload: &Value) -> TestResult {
    let mut tasks = Vec::with_capacity(8);
    for idx in 0..8u64 {
        let app_clone = app.clone();
        let body_clone = payload.clone();
        tasks.push(tokio::spawn(async move {
            if idx >= 4 {
                tokio::time::sleep(std::time::Duration::from_micros((idx - 3) * 500)).await;
            }
            send_json(
                &app_clone,
                Method::POST,
                "/students/enroll",
                Some("admin-token"),
                None,
                Some(body_clone),
            )
            .await
            .map_err(|e| e.to_string())
        }));
    }
    let mut responses = Vec::with_capacity(8);
    for task in tasks {
        responses.push(task.await??);
    }
    let first_id = responses[0].1["data"]["studentId"].clone();
    let mut created_fresh = 0usize;
    let mut already_count = 0usize;
    for (status, body) in responses {
        assert_eq!(status, StatusCode::CREATED, "unexpected response: {body}");
        assert_eq!(body["data"]["studentId"], first_id);
        match body["data"]["alreadyEnrolled"].as_bool() {
            Some(false) => created_fresh += 1,
            Some(true) => already_count += 1,
            None => return Err("missing alreadyEnrolled boolean".into()),
        }
    }
    assert_eq!(created_fresh, 1);
    assert_eq!(already_count, 7);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_with_relations_enrolls_student_when_classroom_id_is_provided(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), admin_identities())?;
    let user_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let occ_id = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": { "id": user_id }
        })))
        .mount(&server)
        .await;
    mount_active_semester(&server, semester_id, ay_id).await;
    mount_classroom_detail(&server, classroom_id, grade_id, ay_id).await;
    mount_json_post(
        &server,
        "/profiles/by-ids",
        json!([sample_profile_summary(user_id, "Nadia Putri")]),
    )
    .await;
    mount_json_post(
        &server,
        "/grades/by-ids",
        json!([{ "id": grade_id, "name": "Kelas 7", "level": 7 }]),
    )
    .await;
    mount_json_post(
        &server,
        "/classrooms/by-ids",
        json!([{
            "id": classroom_id,
            "code": "7A",
            "name": "A",
            "gradeId": grade_id,
            "academicYearId": ay_id,
            "capacity": 32,
            "gradeLevel": 7,
            "gradeName": "Kelas 7"
        }]),
    )
    .await;

    let (status, body) = send_json(
        &app,
        Method::POST,
        "/students/with-relations",
        Some("admin-token"),
        None,
        Some(json!({
            "nis": "2026701",
            "nisn": "0107000001",
            "name": "Nadia Putri",
            "nik": "3204014504100701",
            "gender": "FEMALE",
            "birthPlace": "Bandung",
            "birthDate": "2010-07-01",
            "gradeId": grade_id,
            "classroomId": classroom_id,
            "parents": [sample_parent_json("3204010101800701", occ_id, "FATHER", true)]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["enrollments"][0]["classroom"]["code"], "7A");

    let student_id = body["data"]["id"].as_str().ok_or("missing student id")?;
    let enrolled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments \
         WHERE student_id = $1::uuid AND classroom_id = $2 AND semester_id = $3 \
           AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(enrolled, 1);
    Ok(())
}
