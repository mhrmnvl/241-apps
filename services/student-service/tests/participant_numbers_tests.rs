mod common;

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::participant_numbers::domain::{
    ExistingParticipantNumber, IssuanceCandidate, build_prefix, plan_issuance,
};
use student_service::modules::participant_numbers::{ParticipantNumbersApi, router};
use student_service::modules::students::router as students_router;
use tokio::sync::Barrier;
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
    Ok(router().with_state(state))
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
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

async fn insert_student(
    pool: &PgPool,
    nis: &str,
    grade_id: Option<Uuid>,
    deleted: bool,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let user_id = Uuid::new_v4();
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status, grade_id, deleted_at) \
         VALUES ($1, $2, '', 'ACTIVE', $3, CASE WHEN $4 THEN now() ELSE NULL END) \
         RETURNING id",
    )
    .bind(user_id)
    .bind(nis)
    .bind(grade_id)
    .bind(deleted)
    .fetch_one(pool)
    .await?;
    Ok((id, user_id))
}

async fn insert_enrollment(
    pool: &PgPool,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}

async fn mount_semester_context(
    server: &MockServer,
    semester_id: Uuid,
    academic_year_name: Option<&str>,
    sequence: i32,
) {
    let payload = json!({
        "statusCode": 200,
        "data": {
            "id": semester_id,
            "academicYearId": Uuid::new_v4(),
            "academicYearName": academic_year_name,
            "typeId": Uuid::new_v4(),
            "typeCode": "ODD", "typeName": "Ganjil",
            "isActive": true,
            "sequence": sequence
        }
    });
    Mock::given(method("GET"))
        .and(path(format!("/semesters/{semester_id}/context")))
        .respond_with(ResponseTemplate::new(200).set_body_json(payload))
        .mount(server)
        .await;
}

async fn mount_missing_semester(server: &MockServer, semester_id: Uuid) {
    Mock::given(method("GET"))
        .and(path(format!("/semesters/{semester_id}/context")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": Value::Null
        })))
        .mount(server)
        .await;
}

async fn mount_issue_lookups(
    server: &MockServer,
    profiles: Vec<Value>,
    classrooms: Vec<Value>,
    grades: Vec<Value>,
) {
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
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
        .and(path("/grades/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": grades
        })))
        .mount(server)
        .await;
}

fn classroom_json(id: Uuid, code: &str, grade_level: Option<i32>) -> Value {
    json!({
        "id": id,
        "code": code,
        "name": code,
        "gradeId": Uuid::new_v4(),
        "academicYearId": Uuid::new_v4(),
        "capacity": 30,
        "gradeLevel": grade_level,
        "gradeName": Value::Null
    })
}

async fn fetch_numbers_map(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<HashMap<Uuid, String>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT student_id, number FROM student_participant_numbers WHERE semester_id = $1",
    )
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

#[test]
fn domain_build_prefix_validates_year_and_sequence() -> TestResult {
    assert_eq!(build_prefix(Some("2026/2027"), 1)?, "241-261-");
    assert_eq!(build_prefix(Some("2005/2006"), 2)?, "241-052-");
    for (year, sequence, code) in [
        (None, 1, "INVALID_ACADEMIC_YEAR_NAME"),
        (Some("202/203"), 1, "INVALID_ACADEMIC_YEAR_NAME"),
        (Some("2026/2027"), 0, "INVALID_SEMESTER_SEQUENCE"),
        (Some("2026/2027"), 10, "INVALID_SEMESTER_SEQUENCE"),
    ] {
        let refused = build_prefix(year, sequence).err().ok_or("expected 422")?;
        assert_eq!(refused.into_refusal().code, code);
    }
    Ok(())
}

#[test]
fn domain_plan_issuance_sorts_and_resumes_from_existing_ordinals() {
    let (s1, s2, s3, s4) = (
        Uuid::from_u128(1),
        Uuid::from_u128(2),
        Uuid::from_u128(3),
        Uuid::from_u128(4),
    );
    let existing = vec![ExistingParticipantNumber {
        student_id: s1,
        grade_level: 7,
        ordinal: 2,
    }];
    let candidates = vec![
        IssuanceCandidate {
            student_id: s1,
            nis: "0001".to_owned(),
            name: Some("Aaa".to_owned()),
            grade_level: 7,
        },
        IssuanceCandidate {
            student_id: s4,
            nis: "0002".to_owned(),
            name: Some("   ".to_owned()),
            grade_level: 7,
        },
        IssuanceCandidate {
            student_id: s3,
            nis: "0002".to_owned(),
            name: None,
            grade_level: 7,
        },
        IssuanceCandidate {
            student_id: s2,
            nis: "0009".to_owned(),
            name: Some("budi".to_owned()),
            grade_level: 7,
        },
    ];
    let drafts = plan_issuance("241-261-", &existing, &candidates);
    let ids: Vec<(Uuid, String)> = drafts
        .into_iter()
        .map(|row| (row.student_id, row.number))
        .collect();
    assert_eq!(
        ids,
        vec![
            (s2, "241-261-07-003".to_owned()),
            (s3, "241-261-07-004".to_owned()),
            (s4, "241-261-07-005".to_owned()),
        ]
    );
}

#[test]
fn openapi_exposes_all_five_participant_number_operations() -> TestResult {
    let doc = serde_json::to_value(ParticipantNumbersApi::openapi())?;
    let paths = doc["paths"]
        .as_object()
        .ok_or("openapi paths object missing")?;
    for (route, verb) in [
        ("/students/me/participant-number", "get"),
        ("/students/{id}/participant-number", "get"),
        ("/students/by-id/{studentId}/participant-number", "get"),
        ("/students/participant-numbers/issue", "post"),
        ("/students/participant-numbers/lookup", "post"),
    ] {
        assert!(paths[route][verb].is_object());
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn issue_formats_241_yyseq_grade_ordinal_sorts_by_grade_name_nis_skips_ungraded_and_is_idempotent(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(
        pool.clone(),
        &server.uri(),
        Arc::new(MockIdentityPort::new()),
    )?;

    let semester_id = Uuid::new_v4();
    let class_7a = Uuid::new_v4();
    let class_8_fallback = Uuid::new_v4();
    let class_ungraded = Uuid::new_v4();
    let grade_8_id = Uuid::new_v4();

    let (budi_id, budi_uid) = insert_student(&pool, "2026001", None, false).await?;
    let (ani_id, ani_uid) = insert_student(&pool, "2026003", None, false).await?;
    let (unnamed_hi_id, unnamed_hi_uid) = insert_student(&pool, "2026002", None, false).await?;
    let (unnamed_lo_id, unnamed_lo_uid) = insert_student(&pool, "2026000", None, false).await?;
    let (fallback_id, fallback_uid) =
        insert_student(&pool, "2026004", Some(grade_8_id), false).await?;
    let (ungraded_id, ungraded_uid) = insert_student(&pool, "2026009", None, false).await?;
    let (dropped_id, _dropped_uid) = insert_student(&pool, "2026010", None, false).await?;

    insert_enrollment(&pool, budi_id, class_7a, semester_id, "ACTIVE").await?;
    insert_enrollment(&pool, ani_id, class_7a, semester_id, "ACTIVE").await?;
    insert_enrollment(&pool, unnamed_hi_id, class_7a, semester_id, "ACTIVE").await?;
    insert_enrollment(&pool, unnamed_lo_id, class_7a, semester_id, "ACTIVE").await?;
    insert_enrollment(&pool, fallback_id, class_8_fallback, semester_id, "ACTIVE").await?;
    insert_enrollment(&pool, ungraded_id, class_ungraded, semester_id, "ACTIVE").await?;
    insert_enrollment(&pool, dropped_id, class_7a, semester_id, "DROPPED").await?;

    mount_semester_context(&server, semester_id, Some("2026/2027"), 1).await;
    let mut blank_profile = sample_profile_summary(unnamed_hi_uid, "   ");
    blank_profile.username = "blank".to_owned();
    mount_issue_lookups(
        &server,
        vec![
            serde_json::to_value(sample_profile_summary(budi_uid, "Budi"))?,
            serde_json::to_value(sample_profile_summary(ani_uid, "ani"))?,
            serde_json::to_value(blank_profile)?,
            serde_json::to_value(sample_profile_summary(fallback_uid, "Dewi"))?,
            serde_json::to_value(sample_profile_summary(ungraded_uid, "Eko"))?,
        ],
        vec![
            classroom_json(class_7a, "7A", Some(7)),
            classroom_json(class_8_fallback, "8A", None),
            classroom_json(class_ungraded, "XX", None),
        ],
        vec![json!({ "id": grade_8_id, "level": 8, "name": "Kelas 8" })],
    )
    .await;

    let (status, first) = send_json(
        &app,
        Method::POST,
        "/students/participant-numbers/issue",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterId": semester_id })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["data"]["issued"], 5);
    assert_eq!(first["data"]["skipped"], json!([ungraded_id]));

    let numbers = fetch_numbers_map(&pool, semester_id).await?;
    assert_eq!(
        numbers.get(&ani_id).map(String::as_str),
        Some("241-261-07-001")
    );
    assert_eq!(
        numbers.get(&budi_id).map(String::as_str),
        Some("241-261-07-002")
    );
    assert_eq!(
        numbers.get(&unnamed_lo_id).map(String::as_str),
        Some("241-261-07-003")
    );
    assert_eq!(
        numbers.get(&unnamed_hi_id).map(String::as_str),
        Some("241-261-07-004")
    );
    assert_eq!(
        numbers.get(&fallback_id).map(String::as_str),
        Some("241-261-08-001")
    );
    assert!(!numbers.contains_key(&ungraded_id));
    assert!(!numbers.contains_key(&dropped_id));
    assert_ne!(unnamed_lo_uid, Uuid::nil());

    let (status2, second) = send_json(
        &app,
        Method::POST,
        "/students/participant-numbers/issue",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterId": semester_id })),
    )
    .await?;
    assert_eq!(status2, StatusCode::OK);
    assert_eq!(second["data"]["issued"], 0);
    assert_eq!(second["data"]["skipped"], json!([ungraded_id]));

    let (late_id, _late_uid) = insert_student(&pool, "2026005", None, false).await?;
    insert_enrollment(&pool, late_id, class_7a, semester_id, "ACTIVE").await?;
    let (status3, third) = send_json(
        &app,
        Method::POST,
        "/students/participant-numbers/issue",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterId": semester_id })),
    )
    .await?;
    assert_eq!(status3, StatusCode::OK);
    assert_eq!(third["data"]["issued"], 1);
    let updated = fetch_numbers_map(&pool, semester_id).await?;
    assert_eq!(
        updated.get(&late_id).map(String::as_str),
        Some("241-261-07-005")
    );
    assert_eq!(
        updated.get(&ani_id).map(String::as_str),
        Some("241-261-07-001")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn issue_returns_404_when_semester_missing_and_422_on_invalid_year_or_sequence(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool, &server.uri(), Arc::new(MockIdentityPort::new()))?;

    let missing_sem = Uuid::new_v4();
    let null_year_sem = Uuid::new_v4();
    let bad_year_sem = Uuid::new_v4();
    let zero_seq_sem = Uuid::new_v4();
    let high_seq_sem = Uuid::new_v4();
    let failing_sem = Uuid::new_v4();

    mount_missing_semester(&server, missing_sem).await;
    mount_semester_context(&server, null_year_sem, None, 1).await;
    mount_semester_context(&server, bad_year_sem, Some("TA-2026"), 1).await;
    mount_semester_context(&server, zero_seq_sem, Some("2026/2027"), 0).await;
    mount_semester_context(&server, high_seq_sem, Some("2026/2027"), 10).await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/{failing_sem}/context")))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let (unauth_status, _) = send_json(
        &app,
        Method::POST,
        "/students/participant-numbers/issue",
        None,
        Some("wrong-token"),
        Some(json!({ "semesterId": missing_sem })),
    )
    .await?;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    let (not_found_status, _) = send_json(
        &app,
        Method::POST,
        "/students/participant-numbers/issue",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterId": missing_sem })),
    )
    .await?;
    assert_eq!(not_found_status, StatusCode::NOT_FOUND);

    let (unavailable_status, _) = send_json(
        &app,
        Method::POST,
        "/students/participant-numbers/issue",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterId": failing_sem })),
    )
    .await?;
    assert_eq!(unavailable_status, StatusCode::SERVICE_UNAVAILABLE);

    for (invalid_sem, code) in [
        (null_year_sem, "INVALID_ACADEMIC_YEAR_NAME"),
        (bad_year_sem, "INVALID_ACADEMIC_YEAR_NAME"),
        (zero_seq_sem, "INVALID_SEMESTER_SEQUENCE"),
        (high_seq_sem, "INVALID_SEMESTER_SEQUENCE"),
    ] {
        let (status, body) = send_json(
            &app,
            Method::POST,
            "/students/participant-numbers/issue",
            None,
            Some(PROVISIONING_TOKEN),
            Some(json!({ "semesterId": invalid_sem })),
        )
        .await?;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["statusCode"], 422);
        assert_eq!(body["code"], code);
        assert!(body["message"].as_str().is_some_and(|m| !m.is_empty()));
        assert!(body["data"].is_null());
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_issue_calls_serialize_via_advisory_lock_without_duplicates_or_gaps(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(
        pool.clone(),
        &server.uri(),
        Arc::new(MockIdentityPort::new()),
    )?;

    let semester_id = Uuid::new_v4();
    let class_7a = Uuid::new_v4();
    let class_8a = Uuid::new_v4();
    let class_none = Uuid::new_v4();

    let mut profiles = Vec::new();
    for idx in 0..4 {
        let (sid, uid) = insert_student(&pool, &format!("2607{idx}"), None, false).await?;
        insert_enrollment(&pool, sid, class_7a, semester_id, "ACTIVE").await?;
        profiles.push(serde_json::to_value(sample_profile_summary(
            uid,
            &format!("Grade7 Student {idx}"),
        ))?);
    }
    for idx in 0..2 {
        let (sid, uid) = insert_student(&pool, &format!("2608{idx}"), None, false).await?;
        insert_enrollment(&pool, sid, class_8a, semester_id, "ACTIVE").await?;
        profiles.push(serde_json::to_value(sample_profile_summary(
            uid,
            &format!("Grade8 Student {idx}"),
        ))?);
    }
    let (ungraded_id, ungraded_uid) = insert_student(&pool, "26990", None, false).await?;
    insert_enrollment(&pool, ungraded_id, class_none, semester_id, "ACTIVE").await?;
    profiles.push(serde_json::to_value(sample_profile_summary(
        ungraded_uid,
        "Ungraded",
    ))?);

    mount_semester_context(&server, semester_id, Some("2026/2027"), 2).await;
    mount_issue_lookups(
        &server,
        profiles,
        vec![
            classroom_json(class_7a, "7A", Some(7)),
            classroom_json(class_8a, "8A", Some(8)),
            classroom_json(class_none, "XX", None),
        ],
        Vec::new(),
    )
    .await;

    let barrier = Arc::new(Barrier::new(4));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let app_clone = app.clone();
        let barrier_clone = Arc::clone(&barrier);
        handles.push(tokio::spawn(async move {
            barrier_clone.wait().await;
            send_json(
                &app_clone,
                Method::POST,
                "/students/participant-numbers/issue",
                None,
                Some(PROVISIONING_TOKEN),
                Some(json!({ "semesterId": semester_id })),
            )
            .await
            .map_err(|err| err.to_string())
        }));
    }

    let mut total_issued: u64 = 0;
    for handle in handles {
        let (status, body) = handle.await??;
        assert_eq!(status, StatusCode::OK);
        total_issued += body["data"]["issued"]
            .as_u64()
            .ok_or("issued count missing")?;
        assert_eq!(body["data"]["skipped"], json!([ungraded_id]));
    }
    assert_eq!(total_issued, 6);

    let g7_ordinals: Vec<i32> = sqlx::query_scalar(
        "SELECT ordinal FROM student_participant_numbers \
         WHERE semester_id = $1 AND grade_level = 7 ORDER BY ordinal ASC",
    )
    .bind(semester_id)
    .fetch_all(&pool)
    .await?;
    let g8_ordinals: Vec<i32> = sqlx::query_scalar(
        "SELECT ordinal FROM student_participant_numbers \
         WHERE semester_id = $1 AND grade_level = 8 ORDER BY ordinal ASC",
    )
    .bind(semester_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(g7_ordinals, vec![1, 2, 3, 4]);
    assert_eq!(g8_ordinals, vec![1, 2]);
    Ok(())
}

async fn assert_lookup_matches(
    app: &Router,
    semester_id: Uuid,
    student_a: Uuid,
    student_b: Uuid,
) -> TestResult {
    let missing = Uuid::new_v4();
    let (status, body) = send_json(
        app,
        Method::POST,
        "/students/participant-numbers/lookup",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({
            "semesterId": semester_id,
            "studentIds": [student_a, student_b, missing]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let entries = body["data"].as_array().ok_or("lookup data not array")?;
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["studentId"], student_a.to_string());
    assert_eq!(entries[0]["number"], "241-261-07-001");
    assert_eq!(entries[1]["studentId"], student_b.to_string());
    assert_eq!(entries[1]["number"], "241-261-07-002");
    Ok(())
}

async fn assert_lookup_bounds_and_auth(
    app: &Router,
    semester_id: Uuid,
    other_semester_id: Uuid,
    student_a: Uuid,
) -> TestResult {
    let (empty_status, empty_body) = send_json(
        app,
        Method::POST,
        "/students/participant-numbers/lookup",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterId": other_semester_id, "studentIds": [] })),
    )
    .await?;
    assert_eq!(empty_status, StatusCode::OK);
    assert_eq!(empty_body["data"], json!([]));

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (max_status, _) = send_json(
        app,
        Method::POST,
        "/students/participant-numbers/lookup",
        None,
        Some(PROVISIONING_TOKEN),
        Some(json!({ "semesterId": semester_id, "studentIds": too_many })),
    )
    .await?;
    assert_eq!(max_status, StatusCode::BAD_REQUEST);

    let (unauth_status, _) = send_json(
        app,
        Method::POST,
        "/students/participant-numbers/lookup",
        None,
        None,
        Some(json!({ "semesterId": semester_id, "studentIds": [student_a] })),
    )
    .await?;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);
    Ok(())
}

async fn assert_internal_get_contract(
    app: &Router,
    semester_old: Uuid,
    student_a: Uuid,
    student_no_enroll: Uuid,
) -> TestResult {
    let cases = [
        (
            format!("/students/by-id/{student_a}/participant-number?semesterId={semester_old}"),
            Some(PROVISIONING_TOKEN),
            StatusCode::OK,
            Some(json!("241-252-07-009")),
        ),
        (
            format!("/students/by-id/{student_a}/participant-number"),
            Some(PROVISIONING_TOKEN),
            StatusCode::OK,
            Some(json!("241-261-07-001")),
        ),
        (
            format!("/students/by-id/{student_no_enroll}/participant-number"),
            Some(PROVISIONING_TOKEN),
            StatusCode::OK,
            Some(Value::Null),
        ),
        (
            format!("/students/by-id/{student_a}/participant-number?semesterId=not-a-uuid"),
            Some(PROVISIONING_TOKEN),
            StatusCode::BAD_REQUEST,
            None,
        ),
        (
            format!("/students/by-id/{student_a}/participant-number"),
            None,
            StatusCode::UNAUTHORIZED,
            None,
        ),
    ];
    for (uri, token, expected_status, expected_num) in cases {
        let (status, body) = send_json(app, Method::GET, &uri, None, token, None).await?;
        assert_eq!(status, expected_status);
        if let Some(expected) = expected_num {
            assert_eq!(body["data"]["number"], expected);
        }
    }
    Ok(())
}

async fn assert_me_get_contract(app: &Router) -> TestResult {
    let cases = [
        (
            Some("student-a-token"),
            StatusCode::OK,
            Some(json!("241-261-07-001")),
        ),
        (Some("orphan-user-token"), StatusCode::OK, Some(Value::Null)),
        (Some("no-perm-token"), StatusCode::FORBIDDEN, None),
        (None, StatusCode::UNAUTHORIZED, None),
    ];
    for (bearer, expected_status, expected_num) in cases {
        let (status, body) = send_json(
            app,
            Method::GET,
            "/students/me/participant-number",
            bearer,
            None,
            None,
        )
        .await?;
        assert_eq!(status, expected_status);
        if let Some(expected) = expected_num {
            assert_eq!(body["data"]["number"], expected);
        }
    }
    Ok(())
}

async fn assert_student_get_contract(
    app: &Router,
    semester_active: Uuid,
    semester_old: Uuid,
    student_a: Uuid,
) -> TestResult {
    let cases = [
        (
            format!("/students/{student_a}/participant-number?semesterId={semester_old}"),
            Some("admin-read-token"),
            StatusCode::OK,
            Some(json!("241-252-07-009")),
        ),
        (
            format!("/students/{student_a}/participant-number"),
            Some("admin-read-token"),
            StatusCode::OK,
            Some(json!("241-261-07-001")),
        ),
        (
            format!("/students/{student_a}/participant-number?semesterId=bad"),
            Some("admin-read-token"),
            StatusCode::BAD_REQUEST,
            None,
        ),
        (
            format!("/students/{student_a}/participant-number?semesterId={semester_active}"),
            Some("student-a-token"),
            StatusCode::FORBIDDEN,
            None,
        ),
    ];
    for (uri, bearer, expected_status, expected_num) in cases {
        let (status, body) = send_json(app, Method::GET, &uri, bearer, None, None).await?;
        assert_eq!(status, expected_status);
        if let Some(expected) = expected_num {
            assert_eq!(body["data"]["number"], expected);
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn lookup_and_get_routes_match_exam_service_and_self_service_contracts(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let semester_active = Uuid::new_v4();
    let semester_old = Uuid::new_v4();
    let class_7a = Uuid::new_v4();

    let (student_a, user_a) = insert_student(&pool, "26001", None, false).await?;
    let (student_b, _user_b) = insert_student(&pool, "26002", None, false).await?;
    let (student_no_enroll, _user_c) = insert_student(&pool, "26003", None, false).await?;
    insert_enrollment(&pool, student_a, class_7a, semester_active, "ACTIVE").await?;
    insert_enrollment(&pool, student_b, class_7a, semester_active, "ACTIVE").await?;

    sqlx::query(
        "INSERT INTO student_participant_numbers \
           (student_id, semester_id, grade_level, ordinal, number) \
         VALUES ($1, $2, 7, 1, '241-261-07-001'), \
                ($3, $2, 7, 2, '241-261-07-002'), \
                ($1, $4, 7, 9, '241-252-07-009')",
    )
    .bind(student_a)
    .bind(semester_active)
    .bind(student_b)
    .bind(semester_old)
    .execute(&pool)
    .await?;

    let identity = Arc::new(
        MockIdentityPort::new()
            .with_user("student-a-token", user_a, &["students.read-own"])
            .with_user("orphan-user-token", Uuid::new_v4(), &["students.read-own"])
            .with_user("no-perm-token", user_a, &[])
            .with_user("admin-read-token", Uuid::new_v4(), &["students.read"]),
    );
    let state = build_single_server_state(pool, &server.uri(), identity)?;
    let app = students_router().merge(router()).with_state(state);

    assert_lookup_matches(&app, semester_active, student_a, student_b).await?;
    assert_lookup_bounds_and_auth(&app, semester_active, semester_old, student_a).await?;
    assert_internal_get_contract(&app, semester_old, student_a, student_no_enroll).await?;
    assert_me_get_contract(&app).await?;
    assert_student_get_contract(&app, semester_active, semester_old, student_a).await?;
    Ok(())
}
