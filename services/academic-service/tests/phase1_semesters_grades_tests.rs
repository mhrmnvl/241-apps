mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct LibrarySemesterWire {
    id: Uuid,
    academic_year_name: Option<String>,
    type_name: Option<String>,
    is_active: bool,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct CounselingSemesterWire {
    id: Uuid,
    academic_year_id: Option<Uuid>,
    academic_year_name: Option<String>,
    type_name: Option<String>,
    is_active: bool,
    start_date: Option<String>,
    end_date: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StudentSemesterWire {
    id: Uuid,
    academic_year_id: Uuid,
    academic_year_name: String,
    type_id: Uuid,
    type_name: String,
    is_active: bool,
    start_date: Option<String>,
    end_date: Option<String>,
    sequence: i32,
}

fn data_uuid(body: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = body["data"]["id"].as_str().ok_or("missing data.id")?;
    Ok(Uuid::parse_str(raw)?)
}

async fn insert_year(
    pool: &PgPool,
    name: &str,
    start_year: i32,
    is_active: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(start_year)
    .bind(is_active)
    .fetch_one(pool)
    .await
}

async fn insert_sem_type(pool: &PgPool, name: &str, sequence: i32) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semester_types (code, name, sequence)
         VALUES (CASE WHEN $2 % 2 = 1 THEN 'ODD' ELSE 'EVEN' END, $1, $2) RETURNING id",
    )
    .bind(name)
    .bind(sequence)
    .fetch_one(pool)
    .await
}

async fn insert_semester(
    pool: &PgPool,
    year_id: Uuid,
    type_id: Uuid,
    is_active: bool,
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active, start_date, end_date)
         VALUES ($1, $2, $3, $4::date, $5::date)
         RETURNING id",
    )
    .bind(year_id)
    .bind(type_id)
    .bind(is_active)
    .bind(start_date)
    .bind(end_date)
    .fetch_one(pool)
    .await
}

async fn seed_classroom(
    pool: &PgPool,
    year_id: Uuid,
    level: i32,
    code: &str,
) -> Result<Uuid, sqlx::Error> {
    let grade_id: Uuid = sqlx::query_scalar(
        "INSERT INTO grades (level, name) VALUES ($1, $2)
         ON CONFLICT (level) WHERE deleted_at IS NULL DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind(level)
    .bind(format!("Grade-{level}"))
    .fetch_one(pool)
    .await?;
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, capacity)
         VALUES ($1, $2, $3, 30) RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .fetch_one(pool)
    .await
}

async fn seed_teaching_assignment(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    subject_name: &str,
) -> Result<Uuid, sqlx::Error> {
    let subject_id: Uuid = sqlx::query_scalar(
        "INSERT INTO subjects (name) VALUES ($1)
         ON CONFLICT (name) WHERE deleted_at IS NULL DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind(subject_name)
    .fetch_one(pool)
    .await?;
    sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_one(pool)
    .await
}

async fn grant_semester_perms(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity
        .grant(
            "sem",
            &[
                "semesters.read",
                "semesters.create",
                "semesters.update",
                "semesters.delete",
            ],
        )
        .await;
}

async fn grant_grade_perms(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity
        .grant(
            "grade",
            &[
                "classrooms.read",
                "classrooms.create",
                "classrooms.update",
                "classrooms.delete",
                "curricula.read",
                "curricula.update",
            ],
        )
        .await;
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_by_academic_year_ordered_sequence_desc_without_student_service_call(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    let year_id = insert_year(&pool, "2025/2026", 2025, true).await?;
    let odd_type = insert_sem_type(&pool, "ODD", 1).await?;
    let even_type = insert_sem_type(&pool, "EVEN", 2).await?;
    let alpha_type = insert_sem_type(&pool, "ALPHA", 2).await?;
    let odd_id = insert_semester(
        &pool,
        year_id,
        odd_type,
        false,
        Some("2025-07-14"),
        Some("2025-12-20"),
    )
    .await?;
    let even_id = insert_semester(
        &pool,
        year_id,
        even_type,
        true,
        Some("2026-01-05"),
        Some("2026-06-20"),
    )
    .await?;
    let alpha_id = insert_semester(&pool, year_id, alpha_type, false, None, None).await?;

    let path = format!("/semesters/by-academic-year/{year_id}");
    assert_eq!(
        send_json(&app.router, Method::GET, &path, None, None, None)
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );

    let (st, body) = app.internal(Method::GET, &path, None).await?;
    assert_eq!(st, StatusCode::OK);
    let items: Vec<StudentSemesterWire> = serde_json::from_value(body["data"].clone())?;
    let ids: Vec<Uuid> = items.iter().map(|item| item.id).collect();
    assert_eq!(ids, vec![alpha_id, even_id, odd_id]);
    assert_eq!(items[1].start_date.as_deref(), Some("2026-01-05"));
    assert_eq!(items[1].end_date.as_deref(), Some("2026-06-20"));
    assert_eq!(items[2].start_date.as_deref(), Some("2025-07-14"));
    assert_eq!(app.student_lookup.call_count(), 0);
    Ok(())
}

async fn assert_semester_context_and_summary(
    app: &TestApp,
    active_id: Uuid,
    deleted_id: Uuid,
) -> TestResult {
    let (ctx_st, ctx_body) = app
        .internal(
            Method::GET,
            &format!("/semesters/{active_id}/context"),
            None,
        )
        .await?;
    assert_eq!(ctx_st, StatusCode::OK);
    let ctx: StudentSemesterWire = serde_json::from_value(ctx_body["data"].clone())?;
    assert_eq!(ctx.id, active_id);
    assert_eq!(ctx.type_name, "EVEN");
    assert_eq!(ctx.academic_year_name, "2026/2027");

    let (del_ctx_st, del_ctx_body) = app
        .internal(
            Method::GET,
            &format!("/semesters/{deleted_id}/context"),
            None,
        )
        .await?;
    assert_eq!(del_ctx_st, StatusCode::OK);
    assert!(del_ctx_body["data"].is_null());

    let (sum_st, sum_body) = app
        .internal(
            Method::GET,
            &format!("/semesters/{active_id}/summary"),
            None,
        )
        .await?;
    assert_eq!(sum_st, StatusCode::OK);
    assert_eq!(
        sum_body["data"],
        json!({
            "id": active_id,
            "typeName": "EVEN",
            "academicYearName": "2026/2027"
        })
    );

    let (miss_st, miss_body) = app
        .internal(
            Method::GET,
            &format!("/semesters/{}/summary", Uuid::new_v4()),
            None,
        )
        .await?;
    assert_eq!(miss_st, StatusCode::OK);
    assert!(miss_body["data"].is_null());
    Ok(())
}

async fn assert_semester_by_ids(app: &TestApp, s1: Uuid, s2: Uuid, deleted_id: Uuid) -> TestResult {
    let (empty_st, empty_body) = app
        .internal(
            Method::POST,
            "/semesters/by-ids",
            Some(json!({ "ids": [] })),
        )
        .await?;
    assert_eq!(empty_st, StatusCode::OK);
    assert_eq!(empty_body["data"], json!([]));

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (bad_st, _) = app
        .internal(
            Method::POST,
            "/semesters/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?;
    assert_eq!(bad_st, StatusCode::BAD_REQUEST);

    let (ok_st, ok_body) = app
        .internal(
            Method::POST,
            "/semesters/by-ids",
            Some(json!({ "ids": [s1, s2, deleted_id, s1] })),
        )
        .await?;
    assert_eq!(ok_st, StatusCode::OK);
    let rows: Vec<StudentSemesterWire> = serde_json::from_value(ok_body["data"].clone())?;
    assert_eq!(rows.len(), 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_list_and_active_wire_compat_library_counseling_student(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    let y2025 = insert_year(&pool, "2025/2026", 2025, false).await?;
    let y2026 = insert_year(&pool, "2026/2027", 2026, true).await?;
    let odd = insert_sem_type(&pool, "ODD", 1).await?;
    let even = insert_sem_type(&pool, "EVEN", 2).await?;

    let s_old = insert_semester(&pool, y2025, even, false, None, None).await?;
    let s_odd = insert_semester(
        &pool,
        y2026,
        odd,
        false,
        Some("2026-07-13"),
        Some("2026-12-19"),
    )
    .await?;
    let s_active = insert_semester(
        &pool,
        y2026,
        even,
        true,
        Some("2027-01-04"),
        Some("2027-06-19"),
    )
    .await?;
    let deleted_id: Uuid = sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active, deleted_at)
         VALUES ($1, $2, false, now()) RETURNING id",
    )
    .bind(y2025)
    .bind(odd)
    .fetch_one(&pool)
    .await?;

    let (act_st, act_body) = app.internal(Method::GET, "/semesters/active", None).await?;
    assert_eq!(act_st, StatusCode::OK);
    let lib_active: LibrarySemesterWire = serde_json::from_value(act_body["data"].clone())?;
    let cou_active: CounselingSemesterWire = serde_json::from_value(act_body["data"].clone())?;
    let stu_active: StudentSemesterWire = serde_json::from_value(act_body["data"].clone())?;
    assert_eq!(lib_active.id, s_active);
    assert_eq!(cou_active.start_date.as_deref(), Some("2027-01-04"));
    assert_eq!(stu_active.sequence, 2);
    assert!(stu_active.is_active);

    let (list_st, list_body) = app.internal(Method::GET, "/semesters/list", None).await?;
    assert_eq!(list_st, StatusCode::OK);
    let lib_list: Vec<LibrarySemesterWire> = serde_json::from_value(list_body["data"].clone())?;
    let cou_list: Vec<CounselingSemesterWire> = serde_json::from_value(list_body["data"].clone())?;
    let stu_list: Vec<StudentSemesterWire> = serde_json::from_value(list_body["data"].clone())?;
    assert_eq!(lib_list.len(), 3);
    assert_eq!(cou_list.len(), 3);
    assert_eq!(stu_list[0].id, s_active);
    assert_eq!(stu_list[1].id, s_odd);
    assert_eq!(stu_list[2].id, s_old);

    assert_semester_context_and_summary(&app, s_active, deleted_id).await?;
    assert_semester_by_ids(&app, s_old, s_active, deleted_id).await?;
    assert_eq!(app.student_lookup.call_count(), 0);
    Ok(())
}

async fn assert_semester_create_rejects_invalid(
    app: &TestApp,
    active_year: Uuid,
    inactive_year: Uuid,
    odd_type: Uuid,
) -> TestResult {
    assert_eq!(
        app.bearer(Method::GET, "/semesters", "none", None).await?.0,
        StatusCode::FORBIDDEN
    );
    let cases = [
        (
            json!({
                "academicYearId": active_year,
                "typeId": odd_type,
                "startDate": "2025-12-20",
                "endDate": "2025-12-20"
            }),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({
                "academicYearId": inactive_year,
                "typeId": odd_type,
                "isActive": true
            }),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({ "academicYearId": Uuid::new_v4(), "typeId": odd_type }),
            StatusCode::NOT_FOUND,
        ),
        (
            json!({ "academicYearId": active_year, "typeId": Uuid::new_v4() }),
            StatusCode::NOT_FOUND,
        ),
    ];
    for (payload, expected) in cases {
        let (st, _) = app
            .bearer(Method::POST, "/semesters", "sem", Some(payload))
            .await?;
        assert_eq!(st, expected);
    }
    Ok(())
}

async fn assert_semester_create_validation(
    app: &TestApp,
    active_year: Uuid,
    inactive_year: Uuid,
    odd_type: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    assert_semester_create_rejects_invalid(app, active_year, inactive_year, odd_type).await?;
    let (st_ok, body) = app
        .bearer(
            Method::POST,
            "/semesters",
            "sem",
            Some(json!({
                "academicYearId": active_year,
                "typeId": odd_type,
                "startDate": "2025-07-14T00:00:00.000Z",
                "endDate": "2025-12-20",
                "isActive": true
            })),
        )
        .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(body["data"]["startDate"], json!("2025-07-14"));
    assert_eq!(body["data"]["endDate"], json!("2025-12-20"));
    assert_eq!(body["data"]["isActive"], json!(true));
    assert!(body["data"].get("_count").is_none());

    let (dup, _) = app
        .bearer(
            Method::POST,
            "/semesters",
            "sem",
            Some(json!({ "academicYearId": active_year, "typeId": odd_type })),
        )
        .await?;
    assert_eq!(dup, StatusCode::CONFLICT);
    data_uuid(&body)
}

async fn assert_semester_patch_rules(app: &TestApp, path: &str, inactive_year: Uuid) -> TestResult {
    let cases = [
        (
            json!({ "isActive": false }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            json!({ "startDate": "2025-12-21" }),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({ "academicYearId": inactive_year }),
            StatusCode::BAD_REQUEST,
        ),
    ];
    let (cleared_st, cleared) = app
        .bearer(
            Method::PATCH,
            path,
            "sem",
            Some(json!({ "startDate": null })),
        )
        .await?;
    assert_eq!(cleared_st, StatusCode::OK);
    assert!(cleared["data"]["startDate"].is_null());
    assert_eq!(cleared["data"]["endDate"], json!("2025-12-20"));
    for (payload, expected) in cases {
        let (st, _) = app
            .bearer(Method::PATCH, path, "sem", Some(payload))
            .await?;
        assert_eq!(st, expected);
    }
    Ok(())
}

async fn assert_semester_patch_and_activation(
    app: &TestApp,
    sem_id: Uuid,
    active_year: Uuid,
    inactive_year: Uuid,
    even_type: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let path = format!("/semesters/{sem_id}");
    assert_semester_patch_rules(app, &path, inactive_year).await?;

    let (s2_st, s2_body) = app
        .bearer(
            Method::POST,
            "/semesters",
            "sem",
            Some(json!({
                "academicYearId": active_year,
                "typeId": even_type,
                "isActive": false
            })),
        )
        .await?;
    assert_eq!(s2_st, StatusCode::CREATED);
    let s2_id = data_uuid(&s2_body)?;

    let (act_st, act_body) = app
        .bearer(
            Method::PATCH,
            &format!("/semesters/{s2_id}/activate"),
            "sem",
            None,
        )
        .await?;
    assert_eq!(act_st, StatusCode::OK);
    assert_eq!(act_body["data"]["isActive"], json!(true));

    let (old_st, old_body) = app.bearer(Method::GET, &path, "sem", None).await?;
    assert_eq!(old_st, StatusCode::OK);
    assert_eq!(old_body["data"]["isActive"], json!(false));

    let (deact_st, deact_body) = app
        .bearer(
            Method::PATCH,
            &format!("/semesters/{s2_id}/deactivate"),
            "sem",
            None,
        )
        .await?;
    assert_eq!(deact_st, StatusCode::OK);
    assert_eq!(deact_body["data"]["isActive"], json!(false));
    Ok(s2_id)
}

async fn assert_semester_enrollment_and_ta_guards(
    app: &TestApp,
    pool: &PgPool,
    sem_id: Uuid,
    active_year: Uuid,
    inactive_year: Uuid,
) -> TestResult {
    let path = format!("/semesters/{sem_id}");
    app.student_lookup.set_semester_enrollments(sem_id, 3).await;
    assert_eq!(
        app.bearer(
            Method::PATCH,
            &path,
            "sem",
            Some(json!({ "academicYearId": inactive_year })),
        )
        .await?
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        app.bearer(Method::DELETE, &path, "sem", None).await?.0,
        StatusCode::BAD_REQUEST
    );

    app.student_lookup.set_semester_enrollments(sem_id, 0).await;
    let classroom_id = seed_classroom(pool, active_year, 7, "7A").await?;
    let ta_id = seed_teaching_assignment(pool, classroom_id, sem_id, "Matematika").await?;
    assert_eq!(
        app.bearer(Method::DELETE, &path, "sem", None).await?.0,
        StatusCode::BAD_REQUEST
    );
    sqlx::query("UPDATE teaching_assignments SET deleted_at = now() WHERE id = $1")
        .bind(ta_id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn assert_semester_dependents_and_delete(
    app: &TestApp,
    pool: &PgPool,
    sem_id: Uuid,
    active_year: Uuid,
    inactive_year: Uuid,
    odd_type: Uuid,
) -> TestResult {
    assert_semester_enrollment_and_ta_guards(app, pool, sem_id, active_year, inactive_year).await?;
    let path = format!("/semesters/{sem_id}");
    assert_eq!(
        app.bearer(
            Method::PATCH,
            &format!("/semesters/{sem_id}/activate"),
            "sem",
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    assert_eq!(
        app.bearer(Method::DELETE, &path, "sem", None).await?.0,
        StatusCode::BAD_REQUEST
    );
    app.bearer(
        Method::PATCH,
        &format!("/semesters/{sem_id}/deactivate"),
        "sem",
        None,
    )
    .await?;
    assert_eq!(
        app.bearer(Method::DELETE, &path, "sem", None).await?.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        app.bearer(
            Method::POST,
            "/semesters",
            "sem",
            Some(json!({ "academicYearId": active_year, "typeId": odd_type })),
        )
        .await?
        .0,
        StatusCode::CREATED
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_lifecycle_date_validation_and_dependent_guard(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_semester_perms(&app).await;
    let active_year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let inactive_year = insert_year(&pool, "2024/2025", 2024, false).await?;
    let odd_type = insert_sem_type(&pool, "ODD", 1).await?;
    let even_type = insert_sem_type(&pool, "EVEN", 2).await?;

    let sem_id =
        assert_semester_create_validation(&app, active_year, inactive_year, odd_type).await?;
    let _s2 =
        assert_semester_patch_and_activation(&app, sem_id, active_year, inactive_year, even_type)
            .await?;
    assert_semester_dependents_and_delete(&app, &pool, sem_id, active_year, inactive_year, odd_type)
        .await
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_delete_blocks_for_supervisor_structure_and_calendar_dependents(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_semester_perms(&app).await;
    let year_id = insert_year(&pool, "2025/2026", 2025, true).await?;
    let odd_type = insert_sem_type(&pool, "ODD", 1).await?;
    let sem_id = insert_semester(&pool, year_id, odd_type, false, None, None).await?;
    let classroom_id = seed_classroom(&pool, year_id, 8, "8A").await?;
    let path = format!("/semesters/{sem_id}");

    let sup_id: Uuid = sqlx::query_scalar(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(classroom_id)
    .bind(Uuid::new_v4())
    .bind(sem_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        app.bearer(Method::DELETE, &path, "sem", None).await?.0,
        StatusCode::BAD_REQUEST
    );
    sqlx::query("UPDATE classroom_supervisors SET deleted_at = now() WHERE id = $1")
        .bind(sup_id)
        .execute(&pool)
        .await?;

    let struct_id: Uuid = sqlx::query_scalar(
        "INSERT INTO classroom_structures (classroom_id, semester_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(classroom_id)
    .bind(sem_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        app.bearer(Method::DELETE, &path, "sem", None).await?.0,
        StatusCode::BAD_REQUEST
    );
    sqlx::query("UPDATE classroom_structures SET deleted_at = now() WHERE id = $1")
        .bind(struct_id)
        .execute(&pool)
        .await?;

    let cal_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_calendar_types (name) VALUES ('Ujian') RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO academic_calendars (academic_year_id, semester_id, title, type_id, start_date, end_date)
         VALUES ($1, $2, 'PTS', $3, '2025-10-01', '2025-10-05')",
    )
    .bind(year_id)
    .bind(sem_id)
    .bind(cal_type_id)
    .execute(&pool)
    .await?;
    assert_eq!(
        app.bearer(Method::DELETE, &path, "sem", None).await?.0,
        StatusCode::BAD_REQUEST
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_public_list_enriches_counts_and_clamps_pagination(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_semester_perms(&app).await;
    let y2025 = insert_year(&pool, "2025/2026", 2025, true).await?;
    let y2024 = insert_year(&pool, "2024/2025", 2024, false).await?;
    let odd = insert_sem_type(&pool, "ODD", 1).await?;
    let even = insert_sem_type(&pool, "EVEN", 2).await?;

    let s2025_odd = insert_semester(&pool, y2025, odd, true, None, None).await?;
    let s2025_even = insert_semester(&pool, y2025, even, false, None, None).await?;
    let s2024_odd = insert_semester(&pool, y2024, odd, false, None, None).await?;

    let c_id = seed_classroom(&pool, y2025, 7, "7B").await?;
    seed_teaching_assignment(&pool, c_id, s2025_odd, "Fiqih").await?;
    seed_teaching_assignment(&pool, c_id, s2025_odd, "Aqidah").await?;
    app.student_lookup
        .set_semester_enrollments(s2025_odd, 42)
        .await;
    app.student_lookup
        .set_semester_enrollments(s2025_even, 10)
        .await;

    let (bad_bool, _) = app
        .bearer(Method::GET, "/semesters?isActive=foo", "sem", None)
        .await?;
    assert_eq!(bad_bool, StatusCode::BAD_REQUEST);

    let (st, body) = app
        .bearer(Method::GET, "/semesters?limit=500", "sem", None)
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["meta"]["limit"], json!(100));
    assert_eq!(body["meta"]["total"], json!(3));
    assert_eq!(body["data"][0]["id"], json!(s2025_odd));
    assert_eq!(body["data"][0]["_count"]["enrollments"], json!(42));
    assert_eq!(body["data"][0]["_count"]["teachingAssignments"], json!(2));
    assert_eq!(body["data"][1]["id"], json!(s2025_even));
    assert_eq!(body["data"][1]["_count"]["enrollments"], json!(10));
    assert_eq!(body["data"][1]["_count"]["teachingAssignments"], json!(0));
    assert_eq!(body["data"][2]["id"], json!(s2024_odd));

    let (flt_st, flt_body) = app
        .bearer(
            Method::GET,
            &format!("/semesters?search=2025&academicYearId={y2025}&isActive=true"),
            "sem",
            None,
        )
        .await?;
    assert_eq!(flt_st, StatusCode::OK);
    assert_eq!(flt_body["meta"]["total"], json!(1));
    assert_eq!(flt_body["data"][0]["id"], json!(s2025_odd));
    Ok(())
}

async fn assert_grade_create_validation(app: &TestApp) -> Result<Uuid, Box<dyn std::error::Error>> {
    assert_eq!(
        app.bearer(Method::GET, "/grades", "none", None).await?.0,
        StatusCode::FORBIDDEN
    );
    for bad in [
        json!({ "level": 0, "name": "Zero" }),
        json!({ "level": 16, "name": "Sixteen" }),
        json!({ "level": 7, "name": "   " }),
        json!({ "level": 7, "name": "a".repeat(51) }),
    ] {
        let (st, _) = app
            .bearer(Method::POST, "/grades", "grade", Some(bad))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (st7, body7) = app
        .bearer(
            Method::POST,
            "/grades",
            "grade",
            Some(json!({ "level": 7, "name": "  VII  " })),
        )
        .await?;
    assert_eq!(st7, StatusCode::CREATED);
    assert_eq!(body7["data"]["name"], json!("VII"));
    assert_eq!(body7["data"]["isActive"], json!(true));
    data_uuid(&body7)
}

async fn assert_grades_crud(app: &TestApp) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let g7 = assert_grade_create_validation(app).await?;
    for dup in [
        json!({ "level": 7, "name": "Seven" }),
        json!({ "level": 8, "name": "VII" }),
    ] {
        assert_eq!(
            app.bearer(Method::POST, "/grades", "grade", Some(dup))
                .await?
                .0,
            StatusCode::CONFLICT
        );
    }

    let (st8, body8) = app
        .bearer(
            Method::POST,
            "/grades",
            "grade",
            Some(json!({ "level": 8, "name": "VIII", "isActive": false })),
        )
        .await?;
    assert_eq!(st8, StatusCode::CREATED);
    let g8 = data_uuid(&body8)?;

    assert_eq!(
        app.bearer(Method::GET, "/grades?isActive=foo", "grade", None)
            .await?
            .0,
        StatusCode::BAD_REQUEST
    );
    let (list_st, list_body) = app
        .bearer(Method::GET, "/grades?limit=500&search=VI", "grade", None)
        .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["limit"], json!(100));
    assert_eq!(list_body["meta"]["total"], json!(2));
    assert_eq!(list_body["data"][0]["level"], json!(7));
    assert_eq!(list_body["data"][1]["level"], json!(8));
    Ok((g7, g8))
}

async fn assert_grades_internal_by_ids(app: &TestApp, g7: Uuid, g8: Uuid) -> TestResult {
    let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    assert_eq!(
        app.internal(
            Method::POST,
            "/grades/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    let (ids_st, ids_body) = app
        .internal(
            Method::POST,
            "/grades/by-ids",
            Some(json!({ "ids": [g8, g7, Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(ids_st, StatusCode::OK);
    assert_eq!(ids_body["data"][0]["id"], json!(g7));
    assert_eq!(ids_body["data"][1]["id"], json!(g8));
    Ok(())
}

async fn assert_grades_internal_by_level(app: &TestApp, g8: Uuid) -> TestResult {
    let (by_lvl_st, by_lvl_body) = app
        .internal(Method::GET, "/grades/by-level/8", None)
        .await?;
    assert_eq!(by_lvl_st, StatusCode::OK);
    assert_eq!(by_lvl_body["data"]["id"], json!(g8));

    let (miss_lvl_st, miss_lvl_body) = app
        .internal(Method::GET, "/grades/by-level/12", None)
        .await?;
    assert_eq!(miss_lvl_st, StatusCode::OK);
    assert!(miss_lvl_body["data"].is_null());
    Ok(())
}

async fn assert_grades_internal(app: &TestApp, g7: Uuid, g8: Uuid) -> TestResult {
    assert_eq!(
        send_json(&app.router, Method::GET, "/grades/active", None, None, None)
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );
    let (act_st, act_body) = app.internal(Method::GET, "/grades/active", None).await?;
    assert_eq!(act_st, StatusCode::OK);
    assert_eq!(
        act_body["data"],
        json!([{ "id": g7, "level": 7, "name": "VII" }])
    );

    let (lvl_st, lvl_body) = app.internal(Method::GET, "/grades/levels", None).await?;
    assert_eq!(lvl_st, StatusCode::OK);
    assert_eq!(lvl_body["data"], json!([7]));

    assert_grades_internal_by_level(app, g8).await?;
    assert_grades_internal_by_ids(app, g7, g8).await
}

async fn insert_curriculum(
    pool: &PgPool,
    year_id: Uuid,
    name: &str,
    is_active: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO curricula (academic_year_id, name, is_active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(year_id)
    .bind(name)
    .bind(is_active)
    .fetch_one(pool)
    .await
}

async fn assert_grade_year_validation_errors(
    app: &TestApp,
    g7: Uuid,
    upcoming_year: Uuid,
    cur_upcoming: Uuid,
    cur_other: Uuid,
) -> TestResult {
    assert_eq!(
        app.bearer(
            Method::GET,
            "/grade-academic-years?academicYearId=not-a-uuid",
            "grade",
            None,
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    for missing in [
        json!({ "gradeId": Uuid::new_v4(), "academicYearId": upcoming_year, "curriculumId": cur_upcoming }),
        json!({ "gradeId": g7, "academicYearId": Uuid::new_v4(), "curriculumId": cur_upcoming }),
        json!({ "gradeId": g7, "academicYearId": upcoming_year, "curriculumId": Uuid::new_v4() }),
    ] {
        assert_eq!(
            app.bearer(
                Method::POST,
                "/grade-academic-years",
                "grade",
                Some(missing)
            )
            .await?
            .0,
            StatusCode::NOT_FOUND
        );
    }
    assert_eq!(
        app.bearer(
            Method::POST,
            "/grade-academic-years",
            "grade",
            Some(json!({
                "gradeId": g7,
                "academicYearId": upcoming_year,
                "curriculumId": cur_other
            })),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    Ok(())
}

async fn assert_grade_year_upsert(
    app: &TestApp,
    g7: Uuid,
    upcoming_year: Uuid,
    cur_a: Uuid,
    cur_b: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st1, body1) = app
        .bearer(
            Method::POST,
            "/grade-academic-years",
            "grade",
            Some(json!({ "gradeId": g7, "academicYearId": upcoming_year, "curriculumId": cur_a })),
        )
        .await?;
    assert_eq!(st1, StatusCode::CREATED);
    let mapping_id = data_uuid(&body1)?;
    assert_eq!(body1["data"]["curriculumId"], json!(cur_a));
    assert!(body1["data"].get("curriculaId").is_none());
    assert_eq!(
        body1["data"]["curricula"]["name"],
        json!("Kurikulum Merdeka")
    );

    let (st2, body2) = app
        .bearer(
            Method::POST,
            "/grade-academic-years",
            "grade",
            Some(json!({ "gradeId": g7, "academicYearId": upcoming_year, "curriculumId": cur_b })),
        )
        .await?;
    assert_eq!(st2, StatusCode::CREATED);
    assert_eq!(data_uuid(&body2)?, mapping_id);
    assert_eq!(body2["data"]["curriculumId"], json!(cur_b));
    Ok(mapping_id)
}

async fn assert_grade_year_list_and_delete(
    app: &TestApp,
    upcoming_year: Uuid,
    mapping_id: Uuid,
) -> TestResult {
    let (list_st, list_body) = app
        .bearer(
            Method::GET,
            &format!("/grade-academic-years?academicYearId={upcoming_year}"),
            "grade",
            None,
        )
        .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(
        list_body["meta"],
        json!({ "total": 1, "page": 1, "limit": 10 })
    );
    assert_eq!(list_body["data"][0]["id"], json!(mapping_id));

    let del_path = format!("/grade-academic-years/{mapping_id}");
    assert_eq!(
        app.bearer(Method::DELETE, &del_path, "grade", None)
            .await?
            .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        app.bearer(Method::DELETE, &del_path, "grade", None)
            .await?
            .0,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

async fn assert_grade_academic_years_flow(app: &TestApp, pool: &PgPool, g7: Uuid) -> TestResult {
    let upcoming_year = insert_year(pool, "2027/2028", 2027, false).await?;
    let other_year = insert_year(pool, "2026/2027", 2026, true).await?;
    let cur_a = insert_curriculum(pool, upcoming_year, "Kurikulum Merdeka", false).await?;
    let cur_b = insert_curriculum(pool, upcoming_year, "Kurikulum 2027", true).await?;
    let cur_other = insert_curriculum(pool, other_year, "Kurikulum Lain", true).await?;

    assert_grade_year_validation_errors(app, g7, upcoming_year, cur_a, cur_other).await?;
    let mapping_id = assert_grade_year_upsert(app, g7, upcoming_year, cur_a, cur_b).await?;
    assert_grade_year_list_and_delete(app, upcoming_year, mapping_id).await
}

async fn assert_grade_patch_guards(app: &TestApp, path8: &str) -> TestResult {
    assert_eq!(
        app.bearer(Method::PATCH, path8, "grade", Some(json!({ "level": 7 })))
            .await?
            .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        app.bearer(
            Method::PATCH,
            &format!("/grades/{}", Uuid::new_v4()),
            "grade",
            Some(json!({ "name": "Missing" })),
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

async fn assert_grade_update_delete_and_recreate(app: &TestApp, g8: Uuid) -> TestResult {
    let path8 = format!("/grades/{g8}");
    assert_grade_patch_guards(app, &path8).await?;
    let (patch_st, patch_body) = app
        .bearer(
            Method::PATCH,
            &path8,
            "grade",
            Some(json!({ "name": "VIII-Updated", "isActive": true })),
        )
        .await?;
    assert_eq!(patch_st, StatusCode::OK);
    assert_eq!(patch_body["data"]["name"], json!("VIII-Updated"));
    assert_eq!(patch_body["data"]["isActive"], json!(true));

    assert_eq!(
        app.bearer(Method::DELETE, &path8, "grade", None).await?.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        app.bearer(Method::GET, &path8, "grade", None).await?.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        app.bearer(
            Method::POST,
            "/grades",
            "grade",
            Some(json!({ "level": 8, "name": "VIII-Updated" })),
        )
        .await?
        .0,
        StatusCode::CREATED
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn grades_crud_internal_and_grade_academic_years_validation(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_grade_perms(&app).await;
    let (g7, g8) = assert_grades_crud(&app).await?;
    assert_grades_internal(&app, g7, g8).await?;
    assert_grade_academic_years_flow(&app, &pool, g7).await?;
    assert_grade_update_delete_and_recreate(&app, g8).await
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_parallel_activate_idempotency_and_fail_closed_503(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_semester_perms(&app).await;
    let active_year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let inactive_year = insert_year(&pool, "2024/2025", 2024, false).await?;
    let odd = insert_sem_type(&pool, "ODD", 1).await?;
    let even = insert_sem_type(&pool, "EVEN", 2).await?;
    let sem_a = insert_semester(&pool, active_year, odd, false, None, None).await?;
    let sem_b = insert_semester(&pool, active_year, even, false, None, None).await?;
    let sem_inactive_year = insert_semester(&pool, inactive_year, odd, false, None, None).await?;

    assert_eq!(
        app.bearer(
            Method::PATCH,
            &format!("/semesters/{sem_inactive_year}/activate"),
            "sem",
            None,
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let path_a = format!("/semesters/{sem_a}/activate");
    let path_b = format!("/semesters/{sem_b}/activate");
    let (res_a, res_b) = tokio::join!(
        app.bearer(Method::PATCH, &path_a, "sem", None),
        app.bearer(Method::PATCH, &path_b, "sem", None),
    );
    assert_eq!(res_a?.0, StatusCode::OK);
    assert_eq!(res_b?.0, StatusCode::OK);

    let active_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM semesters WHERE is_active = true AND deleted_at IS NULL",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(active_ids.len(), 1);
    let winner = active_ids[0];
    assert_eq!(
        app.bearer(
            Method::PATCH,
            &format!("/semesters/{winner}/activate"),
            "sem",
            None
        )
        .await?
        .0,
        StatusCode::OK
    );

    app.student_lookup.set_fail_503(true);
    assert_eq!(
        app.bearer(Method::GET, "/semesters", "sem", None).await?.0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        app.bearer(
            Method::DELETE,
            &format!("/semesters/{sem_inactive_year}"),
            "sem",
            None
        )
        .await?
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    Ok(())
}

async fn insert_grade(pool: &PgPool, level: i32, name: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO grades (level, name) VALUES ($1, $2) RETURNING id")
        .bind(level)
        .bind(name)
        .fetch_one(pool)
        .await
}

async fn insert_grade_year_mapping(
    pool: &PgPool,
    grade_id: Uuid,
    year_id: Uuid,
    curriculum_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO grade_academic_years (grade_id, academic_year_id, curriculum_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(grade_id)
    .bind(year_id)
    .bind(curriculum_id)
    .fetch_one(pool)
    .await
}

async fn seed_soft_deleted_grade_year_cases(pool: &PgPool) -> Result<(Uuid, Uuid), sqlx::Error> {
    let live_year = insert_year(pool, "2025/2026", 2025, true).await?;
    let dead_year = insert_year(pool, "2024/2025", 2024, false).await?;
    let live_grade = insert_grade(pool, 7, "VII").await?;
    let dead_grade = insert_grade(pool, 8, "VIII").await?;
    let extra_grade = insert_grade(pool, 9, "IX").await?;
    let live_cur = insert_curriculum(pool, live_year, "Kurikulum Live", true).await?;
    let dead_cur = insert_curriculum(pool, live_year, "Kurikulum Dead", true).await?;
    let dead_year_cur = insert_curriculum(pool, dead_year, "Kurikulum Old", true).await?;

    let live_id = insert_grade_year_mapping(pool, live_grade, live_year, live_cur).await?;
    insert_grade_year_mapping(pool, dead_grade, live_year, live_cur).await?;
    insert_grade_year_mapping(pool, extra_grade, live_year, dead_cur).await?;
    insert_grade_year_mapping(pool, live_grade, dead_year, dead_year_cur).await?;

    for (sql, id) in [
        (
            "UPDATE grades SET deleted_at = now() WHERE id = $1",
            dead_grade,
        ),
        (
            "UPDATE curricula SET deleted_at = now() WHERE id = $1",
            dead_cur,
        ),
        (
            "UPDATE academic_years SET deleted_at = now() WHERE id = $1",
            dead_year,
        ),
    ] {
        sqlx::query(sql).bind(id).execute(pool).await?;
    }
    Ok((live_id, dead_year))
}

#[sqlx::test(migrations = "./migrations")]
async fn grade_academic_years_list_excludes_soft_deleted_joined_rows(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_grade_perms(&app).await;
    let (live_id, dead_year) = seed_soft_deleted_grade_year_cases(&pool).await?;

    let (all_st, all_body) = app
        .bearer(Method::GET, "/grade-academic-years", "grade", None)
        .await?;
    assert_eq!(all_st, StatusCode::OK);
    assert_eq!(all_body["meta"]["total"], json!(1));
    assert_eq!(all_body["data"][0]["id"], json!(live_id));

    let (flt_st, flt_body) = app
        .bearer(
            Method::GET,
            &format!("/grade-academic-years?academicYearId={dead_year}"),
            "grade",
            None,
        )
        .await?;
    assert_eq!(flt_st, StatusCode::OK);
    assert_eq!(flt_body["meta"]["total"], json!(0));
    assert_eq!(flt_body["data"], json!([]));
    Ok(())
}

#[test]
fn openapi_registers_semesters_and_grades_operations() {
    let mut doc = utoipa::openapi::OpenApiBuilder::new().build();
    academic_service::modules::merge_openapi(&mut doc);
    let count_for = |prefixes: &[&str]| -> usize {
        doc.paths
            .paths
            .iter()
            .filter(|(path, _)| prefixes.iter().any(|prefix| path.starts_with(prefix)))
            .map(|(_, item)| {
                [&item.get, &item.post, &item.put, &item.patch, &item.delete]
                    .into_iter()
                    .filter(|op| op.is_some())
                    .count()
            })
            .sum()
    };
    assert_eq!(count_for(&["/semesters"]), 13);
    assert_eq!(count_for(&["/grades", "/grade-academic-years"]), 12);
}
