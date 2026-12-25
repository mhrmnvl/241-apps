mod common;

use std::sync::Arc;
use std::time::Duration;

use academic_service::app::build_router;
use academic_service::platform::employee_lookup::{EmployeeLookupPort, EmployeeRef};
use academic_service::platform::profile_lookup::{ProfileLookupPort, ProfileSummary};
use academic_service::platform::student_lookup::{StudentLookupPort, StudentRef};
use academic_service::state::AcademicState;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use common::{
    MockEmployeeLookup, MockProfileLookup, MockStudentLookup, StubIdentityPort, TEST_PROV_TOKEN,
    TestApp, TestResult, send_json,
};
use platform_core::identity::IdentityPort;
use platform_core::time::jakarta_tz;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct ClassroomDetailWire {
    id: Uuid,
    code: String,
    name: Option<String>,
    grade_id: Uuid,
    academic_year_id: Uuid,
    capacity: i32,
    grade_level: Option<i32>,
    grade_name: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct ClassroomSummaryWire {
    id: Uuid,
    code: String,
    name: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct GradeLevelRefWire {
    level: i32,
    name: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct SupervisedClassroomWire {
    id: Uuid,
    code: String,
    name: Option<String>,
    grade_id: Uuid,
    grade_name: Option<String>,
    grade_level: Option<i32>,
}

fn data_uuid(body: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = body["data"]["id"].as_str().ok_or("missing data.id")?;
    Ok(Uuid::parse_str(raw)?)
}

async fn grant_classroom_perms(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity.grant("read", &["classrooms.read"]).await;
    app.identity
        .grant(
            "admin",
            &[
                "classrooms.read",
                "classrooms.create",
                "classrooms.update",
                "classrooms.delete",
            ],
        )
        .await;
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

async fn insert_grade(pool: &PgPool, level: i32, name: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO grades (level, name) VALUES ($1, $2) RETURNING id")
        .bind(level)
        .bind(name)
        .fetch_one(pool)
        .await
}

async fn insert_semester(
    pool: &PgPool,
    year_id: Uuid,
    type_name: &str,
    sequence: i32,
    is_active: bool,
) -> Result<Uuid, sqlx::Error> {
    let type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO semester_types (name, sequence) VALUES ($1, $2) RETURNING id",
    )
    .bind(type_name)
    .bind(sequence)
    .fetch_one(pool)
    .await?;
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, start_date, end_date, is_active)
         VALUES ($1, $2, DATE '2025-07-14', DATE '2025-12-20', $3) RETURNING id",
    )
    .bind(year_id)
    .bind(type_id)
    .bind(is_active)
    .fetch_one(pool)
    .await
}

async fn insert_classroom(
    pool: &PgPool,
    year_id: Uuid,
    grade_id: Uuid,
    code: &str,
    name: Option<&str>,
    capacity: i32,
    is_active: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .bind(name)
    .bind(capacity)
    .bind(is_active)
    .fetch_one(pool)
    .await
}

async fn seed_employee(app: &TestApp, nip: &str, username: &str, name: &str) -> (Uuid, Uuid) {
    let employee_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    app.employee_lookup
        .insert(EmployeeRef {
            id: employee_id,
            user_id,
            nip: Some(nip.to_owned()),
        })
        .await;
    app.profile_lookup
        .insert(ProfileSummary {
            user_id,
            username: username.to_owned(),
            is_active: true,
            name: name.to_owned(),
        })
        .await;
    (employee_id, user_id)
}

async fn seed_student(app: &TestApp, nis: &str, username: &str, name: &str) -> (Uuid, Uuid) {
    let student_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    app.student_lookup
        .insert_student(StudentRef {
            id: student_id,
            user_id,
            nis: nis.to_owned(),
        })
        .await;
    app.profile_lookup
        .insert(ProfileSummary {
            user_id,
            username: username.to_owned(),
            is_active: true,
            name: name.to_owned(),
        })
        .await;
    (student_id, user_id)
}

async fn assert_create_rejections(app: &TestApp, year_a: Uuid, grade_7: Uuid) -> TestResult {
    let (unauth, _) = send_json(&app.router, Method::GET, "/classrooms", None, None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forbid, _) = app.bearer(Method::GET, "/classrooms", "none", None).await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    for bad in [
        json!({ "academicYearId": year_a, "gradeId": grade_7, "code": "VII-A", "capacity": 0 }),
        json!({ "academicYearId": year_a, "gradeId": grade_7, "code": "VII-A", "capacity": 101 }),
        json!({ "academicYearId": year_a, "gradeId": grade_7, "code": "   ", "capacity": 30 }),
        json!({ "academicYearId": year_a, "gradeId": grade_7, "code": "X".repeat(21), "capacity": 30 }),
        json!({ "academicYearId": year_a, "gradeId": grade_7, "code": "VII-A", "name": "N".repeat(101), "capacity": 30 }),
    ] {
        let (st, _) = app
            .bearer(Method::POST, "/classrooms", "admin", Some(bad))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (nf_year, _) = app
        .bearer(
            Method::POST,
            "/classrooms",
            "admin",
            Some(json!({ "academicYearId": Uuid::new_v4(), "gradeId": grade_7, "code": "VII-A", "capacity": 30 })),
        )
        .await?;
    assert_eq!(nf_year, StatusCode::NOT_FOUND);

    let (nf_grade, _) = app
        .bearer(
            Method::POST,
            "/classrooms",
            "admin",
            Some(json!({ "academicYearId": year_a, "gradeId": Uuid::new_v4(), "code": "VII-A", "capacity": 30 })),
        )
        .await?;
    assert_eq!(nf_grade, StatusCode::NOT_FOUND);
    Ok(())
}

async fn assert_create_ok_and_duplicate(
    app: &TestApp,
    year_a: Uuid,
    grade_7: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st_ok, body_ok) = app
        .bearer(
            Method::POST,
            "/classrooms",
            "admin",
            Some(json!({
                "academicYearId": year_a,
                "gradeId": grade_7,
                "code": "  VII-A  ",
                "name": "  Al-Farabi  ",
                "capacity": 32
            })),
        )
        .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(body_ok["data"]["code"], json!("VII-A"));
    assert_eq!(body_ok["data"]["name"], json!("Al-Farabi"));
    assert_eq!(body_ok["data"]["displayName"], json!("VII-A (Al-Farabi)"));
    assert_eq!(body_ok["data"]["isActive"], json!(true));
    assert_eq!(body_ok["data"]["classroomSupervisors"], json!([]));

    let (st_dup, _) = app
        .bearer(
            Method::POST,
            "/classrooms",
            "admin",
            Some(json!({ "academicYearId": year_a, "gradeId": grade_7, "code": "VII-A", "capacity": 28 })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    data_uuid(&body_ok)
}

async fn assert_patch_enrollment_guard(
    app: &TestApp,
    classroom_id: Uuid,
    grade_8: Uuid,
) -> TestResult {
    let path = format!("/classrooms/{classroom_id}");
    let (st_clear, body_clear) = app
        .bearer(Method::PATCH, &path, "admin", Some(json!({ "name": null })))
        .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert!(body_clear["data"]["name"].is_null());
    assert_eq!(body_clear["data"]["displayName"], json!("VII-A"));

    app.student_lookup
        .set_classroom_enrollments(classroom_id, 4)
        .await;
    let calls_before = app.student_lookup.call_count();
    let (st_cap, body_cap) = app
        .bearer(
            Method::PATCH,
            &path,
            "admin",
            Some(json!({ "capacity": 35 })),
        )
        .await?;
    assert_eq!(st_cap, StatusCode::OK);
    assert_eq!(body_cap["data"]["capacity"], json!(35));
    assert_eq!(app.student_lookup.call_count(), calls_before);

    let (st_blocked, _) = app
        .bearer(
            Method::PATCH,
            &path,
            "admin",
            Some(json!({ "gradeId": grade_8 })),
        )
        .await?;
    assert_eq!(st_blocked, StatusCode::CONFLICT);

    app.student_lookup.set_fail_503(true);
    let (st_503, _) = app
        .bearer(
            Method::PATCH,
            &path,
            "admin",
            Some(json!({ "gradeId": grade_8 })),
        )
        .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    app.student_lookup.set_fail_503(false);
    app.student_lookup
        .set_classroom_enrollments(classroom_id, 0)
        .await;
    Ok(())
}

async fn assert_patch_teaching_assignment_guard(
    app: &TestApp,
    pool: &PgPool,
    classroom_id: Uuid,
    year_a: Uuid,
    year_b: Uuid,
    grade_8: Uuid,
) -> TestResult {
    let path = format!("/classrooms/{classroom_id}");
    let sem_a = insert_semester(pool, year_a, "Ganjil", 1, true).await?;
    let subj_id: Uuid =
        sqlx::query_scalar("INSERT INTO subjects (name) VALUES ('Matematika') RETURNING id")
            .fetch_one(pool)
            .await?;
    let ta_id: Uuid = sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(classroom_id)
    .bind(subj_id)
    .bind(sem_a)
    .fetch_one(pool)
    .await?;

    let (st_blocked, _) = app
        .bearer(
            Method::PATCH,
            &path,
            "admin",
            Some(json!({ "academicYearId": year_b })),
        )
        .await?;
    assert_eq!(st_blocked, StatusCode::CONFLICT);

    sqlx::query("UPDATE teaching_assignments SET deleted_at = now() WHERE id = $1")
        .bind(ta_id)
        .execute(pool)
        .await?;
    let (st_ok, moved) = app
        .bearer(
            Method::PATCH,
            &path,
            "admin",
            Some(json!({ "gradeId": grade_8 })),
        )
        .await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(moved["data"]["gradeId"], json!(grade_8));
    Ok(())
}

async fn assert_copy_rejections(
    app: &TestApp,
    year_a: Uuid,
    year_b: Uuid,
    year_empty: Uuid,
) -> TestResult {
    for bad in [
        json!({ "sourceAcademicYearId": year_a, "targetAcademicYearId": year_a }),
        json!({ "sourceAcademicYearId": Uuid::new_v4(), "targetAcademicYearId": year_b }),
        json!({ "sourceAcademicYearId": year_empty, "targetAcademicYearId": year_b }),
    ] {
        let (st, _) = app
            .bearer(Method::POST, "/classrooms/copy", "admin", Some(bad))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn assert_copy_idempotent_and_delete(
    app: &TestApp,
    year_a: Uuid,
    year_b: Uuid,
    grade_7: Uuid,
    classroom_id: Uuid,
) -> TestResult {
    let payload = json!({ "sourceAcademicYearId": year_a, "targetAcademicYearId": year_b });
    let (st_copy1, body_copy1) = app
        .bearer(
            Method::POST,
            "/classrooms/copy",
            "admin",
            Some(payload.clone()),
        )
        .await?;
    assert_eq!(st_copy1, StatusCode::CREATED);
    assert_eq!(body_copy1["data"], json!({ "created": 1, "skipped": 0 }));

    let (st_copy2, body_copy2) = app
        .bearer(Method::POST, "/classrooms/copy", "admin", Some(payload))
        .await?;
    assert_eq!(st_copy2, StatusCode::CREATED);
    assert_eq!(body_copy2["data"], json!({ "created": 0, "skipped": 1 }));

    let path = format!("/classrooms/{classroom_id}");
    let (st_del, _) = app.bearer(Method::DELETE, &path, "admin", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    let (st_gone, _) = app.bearer(Method::GET, &path, "read", None).await?;
    assert_eq!(st_gone, StatusCode::NOT_FOUND);

    let (st_recreate, _) = app
        .bearer(
            Method::POST,
            "/classrooms",
            "admin",
            Some(json!({
                "academicYearId": year_a,
                "gradeId": grade_7,
                "code": "VII-A",
                "name": "   ",
                "capacity": 30
            })),
        )
        .await?;
    assert_eq!(st_recreate, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classrooms_crud_copy_and_update_guard(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_classroom_perms(&app).await;
    let year_a = insert_year(&pool, "2025/2026", 2025, true).await?;
    let year_b = insert_year(&pool, "2026/2027", 2026, false).await?;
    let year_empty = insert_year(&pool, "2027/2028", 2027, false).await?;
    let grade_7 = insert_grade(&pool, 7, "VII").await?;
    let grade_8 = insert_grade(&pool, 8, "VIII").await?;

    assert_create_rejections(&app, year_a, grade_7).await?;
    let classroom_id = assert_create_ok_and_duplicate(&app, year_a, grade_7).await?;
    assert_patch_enrollment_guard(&app, classroom_id, grade_8).await?;
    assert_patch_teaching_assignment_guard(&app, &pool, classroom_id, year_a, year_b, grade_8)
        .await?;
    assert_copy_rejections(&app, year_a, year_b, year_empty).await?;
    assert_copy_idempotent_and_delete(&app, year_a, year_b, grade_7, classroom_id).await
}

async fn assert_public_list_and_get(app: &TestApp, c_7a: Uuid, c_8a: Uuid) -> TestResult {
    let (bad_bool, _) = app
        .bearer(Method::GET, "/classrooms?isActive=yes", "read", None)
        .await?;
    assert_eq!(bad_bool, StatusCode::BAD_REQUEST);

    let (st_list, body_list) = app
        .bearer(
            Method::GET,
            "/classrooms?isActive=true&limit=250",
            "read",
            None,
        )
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(body_list["meta"]["total"], json!(2));
    assert_eq!(body_list["meta"]["limit"], json!(100));
    assert_eq!(body_list["data"][0]["id"], json!(c_7a));
    assert_eq!(
        body_list["data"][0]["displayName"],
        json!("VII-A (Ibnu Sina)")
    );
    assert_eq!(
        body_list["data"][0]["classroomSupervisors"][0]["employee"]["user"]["profile"]["name"],
        json!("Ustadz Ahmad")
    );
    assert_eq!(body_list["data"][1]["id"], json!(c_8a));
    assert_eq!(body_list["data"][1]["displayName"], json!("VIII-A"));
    assert_public_search_and_get_one(app, c_7a).await
}

async fn assert_public_search_and_get_one(app: &TestApp, c_7a: Uuid) -> TestResult {
    let (st_search, body_search) = app
        .bearer(Method::GET, "/classrooms?search=sina", "read", None)
        .await?;
    assert_eq!(st_search, StatusCode::OK);
    assert_eq!(body_search["meta"]["total"], json!(1));

    let (st_one, body_one) = app
        .bearer(Method::GET, &format!("/classrooms/{c_7a}"), "read", None)
        .await?;
    assert_eq!(st_one, StatusCode::OK);
    assert_eq!(body_one["data"]["displayName"], json!("VII-A (Ibnu Sina)"));
    assert_eq!(
        body_one["data"]["classroomSupervisors"][0]["employee"]["nip"],
        json!("198001")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classrooms_public_get_includes_display_name_and_active_semester_supervisor(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_classroom_perms(&app).await;
    let year_active = insert_year(&pool, "2025/2026", 2025, true).await?;
    let year_old = insert_year(&pool, "2024/2025", 2024, false).await?;
    let grade_7 = insert_grade(&pool, 7, "VII").await?;
    let grade_8 = insert_grade(&pool, 8, "VIII").await?;
    let sem_active = insert_semester(&pool, year_active, "Ganjil", 1, true).await?;
    let sem_inactive = insert_semester(&pool, year_active, "Genap", 2, false).await?;

    let c_8a = insert_classroom(&pool, year_active, grade_8, "VIII-A", None, 30, true).await?;
    let c_7a = insert_classroom(
        &pool,
        year_active,
        grade_7,
        "VII-A",
        Some("Ibnu Sina"),
        32,
        true,
    )
    .await?;
    insert_classroom(&pool, year_active, grade_7, "VII-B", None, 25, false).await?;
    insert_classroom(&pool, year_old, grade_7, "VII-OLD", None, 30, true).await?;

    let (emp_active, _) = seed_employee(&app, "198001", "guru.aktif", "Ustadz Ahmad").await;
    let (emp_old, _) = seed_employee(&app, "198002", "guru.lama", "Ustadz Lama").await;
    sqlx::query(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3), ($1, $4, $5)",
    )
    .bind(c_7a)
    .bind(emp_active)
    .bind(sem_active)
    .bind(emp_old)
    .bind(sem_inactive)
    .execute(&pool)
    .await?;

    assert_public_list_and_get(&app, c_7a, c_8a).await
}

async fn assert_internal_list_and_by_year(
    app: &TestApp,
    year_active: Uuid,
    grade_7: Uuid,
    c_7a: Uuid,
    c_8a: Uuid,
) -> TestResult {
    let (unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/classrooms/list",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (st_list, body_list) = app
        .internal(
            Method::GET,
            "/classrooms/list?academicYearId=&gradeId=",
            None,
        )
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    let rows: Vec<ClassroomDetailWire> = serde_json::from_value(body_list["data"].clone())?;
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    assert_eq!(ids, vec![c_7a, c_8a]);
    assert_eq!(rows[0].grade_level, Some(7));

    let (st_flt, body_flt) = app
        .internal(
            Method::GET,
            &format!("/classrooms/list?academicYearId={year_active}&gradeId={grade_7}"),
            None,
        )
        .await?;
    assert_eq!(st_flt, StatusCode::OK);
    let flt: Vec<ClassroomDetailWire> = serde_json::from_value(body_flt["data"].clone())?;
    assert_eq!(flt.len(), 1);
    assert_eq!(flt[0].id, c_7a);

    let (st_ay, body_ay) = app
        .internal(
            Method::GET,
            &format!("/classrooms/by-academic-year/{year_active}"),
            None,
        )
        .await?;
    assert_eq!(st_ay, StatusCode::OK);
    let ay_rows: Vec<ClassroomDetailWire> = serde_json::from_value(body_ay["data"].clone())?;
    assert_eq!(ay_rows.len(), 3);
    Ok(())
}

async fn assert_internal_codes_and_grades(app: &TestApp, year_old: Uuid) -> TestResult {
    let (st_codes, body_codes) = app.internal(Method::GET, "/classrooms/codes", None).await?;
    assert_eq!(st_codes, StatusCode::OK);
    assert_eq!(body_codes["data"], json!(["VII-A", "VIII-A"]));

    let (st_gl, body_gl) = app
        .internal(Method::GET, "/classrooms/grade-levels", None)
        .await?;
    assert_eq!(st_gl, StatusCode::OK);
    let gl: Vec<GradeLevelRefWire> = serde_json::from_value(body_gl["data"].clone())?;
    assert_eq!(gl.len(), 2);

    let (st_old_gl, body_old_gl) = app
        .internal(
            Method::GET,
            &format!("/classrooms/grade-levels?academicYearId={year_old}"),
            None,
        )
        .await?;
    assert_eq!(st_old_gl, StatusCode::OK);
    let old_gl: Vec<GradeLevelRefWire> = serde_json::from_value(body_old_gl["data"].clone())?;
    assert_eq!(
        old_gl,
        vec![GradeLevelRefWire {
            level: 7,
            name: Some("VII".to_owned()),
        }]
    );
    Ok(())
}

async fn assert_internal_by_ids(app: &TestApp, c_7a: Uuid, c_old: Uuid) -> TestResult {
    let (st_empty, body_empty) = app
        .internal(
            Method::POST,
            "/classrooms/by-ids",
            Some(json!({ "ids": [] })),
        )
        .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(body_empty["data"], json!([]));

    let (st_by_ids, body_by_ids) = app
        .internal(
            Method::POST,
            "/classrooms/by-ids",
            Some(json!({ "ids": [c_old, c_7a, Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(st_by_ids, StatusCode::OK);
    let by_ids: Vec<ClassroomDetailWire> = serde_json::from_value(body_by_ids["data"].clone())?;
    assert_eq!(by_ids.len(), 2);

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (st_over, _) = app
        .internal(
            Method::POST,
            "/classrooms/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn assert_internal_detail_summary_and_by_code(app: &TestApp, c_7a: Uuid) -> TestResult {
    let (st_det, body_det) = app
        .internal(Method::GET, &format!("/classrooms/{c_7a}/detail"), None)
        .await?;
    assert_eq!(st_det, StatusCode::OK);
    let det: Option<ClassroomDetailWire> = serde_json::from_value(body_det["data"].clone())?;
    assert_eq!(det.map(|d| d.id), Some(c_7a));

    let (st_sum, body_sum) = app
        .internal(Method::GET, &format!("/classrooms/{c_7a}/summary"), None)
        .await?;
    assert_eq!(st_sum, StatusCode::OK);
    let sum: Option<ClassroomSummaryWire> = serde_json::from_value(body_sum["data"].clone())?;
    assert_eq!(
        sum,
        Some(ClassroomSummaryWire {
            id: c_7a,
            code: "VII-A".to_owned(),
            name: Some("Al-Kindi".to_owned()),
        })
    );

    let (st_none, body_none) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{}/summary", Uuid::new_v4()),
            None,
        )
        .await?;
    assert_eq!(st_none, StatusCode::OK);
    assert!(body_none["data"].is_null());

    let (st_code, body_code) = app
        .internal(Method::GET, "/classrooms/by-code/vii-a", None)
        .await?;
    assert_eq!(st_code, StatusCode::OK);
    let by_code: Option<ClassroomSummaryWire> = serde_json::from_value(body_code["data"].clone())?;
    assert_eq!(by_code.map(|c| c.id), Some(c_7a));
    Ok(())
}

async fn assert_internal_supervisors(
    app: &TestApp,
    c_7a: Uuid,
    emp_id: Uuid,
    sem_active: Uuid,
) -> TestResult {
    let (st_supd, body_supd) = app
        .internal(
            Method::GET,
            &format!("/classrooms/supervised?employeeId={emp_id}&semesterId={sem_active}"),
            None,
        )
        .await?;
    assert_eq!(st_supd, StatusCode::OK);
    let supd: Vec<SupervisedClassroomWire> = serde_json::from_value(body_supd["data"].clone())?;
    assert_eq!(supd.len(), 1);
    assert_eq!(supd[0].id, c_7a);
    assert_eq!(supd[0].grade_level, Some(7));

    let (st_yes, body_yes) = app
        .internal(
            Method::GET,
            &format!(
                "/classrooms/supervises?employeeId={emp_id}&classroomId={c_7a}&semesterId={sem_active}"
            ),
            None,
        )
        .await?;
    assert_eq!(st_yes, StatusCode::OK);
    assert_eq!(body_yes["data"]["supervises"], json!(true));

    let (st_no, body_no) = app
        .internal(
            Method::GET,
            &format!(
                "/classrooms/supervises?employeeId={}&classroomId={c_7a}&semesterId={sem_active}",
                Uuid::new_v4()
            ),
            None,
        )
        .await?;
    assert_eq!(st_no, StatusCode::OK);
    assert_eq!(body_no["data"]["supervises"], json!(false));
    Ok(())
}

async fn seed_context_records(
    app: &TestApp,
    pool: &PgPool,
    c_7a: Uuid,
    sem_active: Uuid,
    emp_id: Uuid,
) -> TestResult {
    let (stu_id, _) = seed_student(app, "2025001", "santri.ketua", "Ahmad Santri").await;
    sqlx::query(
        "INSERT INTO classroom_structures (classroom_id, semester_id, president_id)
         VALUES ($1, $2, $3)",
    )
    .bind(c_7a)
    .bind(sem_active)
    .bind(stu_id)
    .execute(pool)
    .await?;

    for name in ["Bahasa Arab", "Fiqih", "Matematika"] {
        let subj_id: Uuid =
            sqlx::query_scalar("INSERT INTO subjects (name) VALUES ($1) RETURNING id")
                .bind(name)
                .fetch_one(pool)
                .await?;
        sqlx::query(
            "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id, passing_score)
             VALUES ($1, $2, $3, $4, 78)",
        )
        .bind(emp_id)
        .bind(c_7a)
        .bind(subj_id)
        .bind(sem_active)
        .execute(pool)
        .await?;
    }
    Ok(())
}

async fn assert_context_payload(
    app: &TestApp,
    c_7a: Uuid,
    emp_id: Uuid,
    emp_user_id: Uuid,
) -> TestResult {
    let (st_missing, body_missing) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{}/context", Uuid::new_v4()),
            None,
        )
        .await?;
    assert_eq!(st_missing, StatusCode::OK);
    assert!(body_missing["data"].is_null());

    let (st_ctx, body_ctx) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{c_7a}/context?subjectLimit=2"),
            None,
        )
        .await?;
    assert_eq!(st_ctx, StatusCode::OK);
    assert_eq!(
        body_ctx["data"]["classroom"]["displayName"],
        json!("VII-A (Al-Kindi)")
    );
    assert_eq!(body_ctx["data"]["supervisor"]["employeeId"], json!(emp_id));
    assert_eq!(
        body_ctx["data"]["supervisor"]["employee"]["userId"],
        json!(emp_user_id)
    );
    assert_eq!(
        body_ctx["data"]["structure"]["president"]["user"]["profile"]["name"],
        json!("Ahmad Santri")
    );
    assert_eq!(
        body_ctx["data"]["subjects"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(
        body_ctx["data"]["subjects"][0]["subject"]["name"],
        json!("Bahasa Arab")
    );
    Ok(())
}

async fn assert_context_clamping(app: &TestApp, c_7a: Uuid, sem_active: Uuid) -> TestResult {
    let (st_low, body_low) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{c_7a}/context?subjectLimit=0"),
            None,
        )
        .await?;
    assert_eq!(st_low, StatusCode::OK);
    assert_eq!(
        body_low["data"]["subjects"].as_array().map(Vec::len),
        Some(1)
    );

    let (st_high, body_high) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{c_7a}/context?semesterId={sem_active}&subjectLimit=999"),
            None,
        )
        .await?;
    assert_eq!(st_high, StatusCode::OK);
    assert_eq!(
        body_high["data"]["subjects"].as_array().map(Vec::len),
        Some(3)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classrooms_11_internal_endpoints_wire_compat_and_zero_overfetch(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    let year_active = insert_year(&pool, "2025/2026", 2025, true).await?;
    let year_old = insert_year(&pool, "2024/2025", 2024, false).await?;
    let grade_7 = insert_grade(&pool, 7, "VII").await?;
    let grade_8 = insert_grade(&pool, 8, "VIII").await?;
    let sem_active = insert_semester(&pool, year_active, "Ganjil", 1, true).await?;

    let c_7a = insert_classroom(
        &pool,
        year_active,
        grade_7,
        "VII-A",
        Some("Al-Kindi"),
        32,
        true,
    )
    .await?;
    insert_classroom(&pool, year_active, grade_7, "VII-B", None, 28, false).await?;
    let c_8a = insert_classroom(&pool, year_active, grade_8, "VIII-A", None, 30, true).await?;
    let c_old = insert_classroom(&pool, year_old, grade_7, "VII-A", Some("Old"), 30, true).await?;

    let (emp_id, emp_user_id) = seed_employee(&app, "199001", "guru.wali", "Ustadz Wali").await;
    sqlx::query(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3)",
    )
    .bind(c_7a)
    .bind(emp_id)
    .bind(sem_active)
    .execute(&pool)
    .await?;

    assert_internal_list_and_by_year(&app, year_active, grade_7, c_7a, c_8a).await?;
    assert_internal_codes_and_grades(&app, year_old).await?;
    assert_internal_by_ids(&app, c_7a, c_old).await?;
    assert_internal_detail_summary_and_by_code(&app, c_7a).await?;
    assert_internal_supervisors(&app, c_7a, emp_id, sem_active).await?;

    sqlx::query("UPDATE academic_years SET is_active = false WHERE id = $1")
        .bind(year_active)
        .execute(&pool)
        .await?;
    let (st_no_active, body_no_active) =
        app.internal(Method::GET, "/classrooms/list", None).await?;
    assert_eq!(st_no_active, StatusCode::OK);
    let across: Vec<ClassroomDetailWire> = serde_json::from_value(body_no_active["data"].clone())?;
    assert_eq!(across.len(), 3);
    assert_eq!(app.employee_lookup.call_count(), 0);
    assert_eq!(app.profile_lookup.call_count(), 0);

    sqlx::query("UPDATE academic_years SET is_active = true WHERE id = $1")
        .bind(year_active)
        .execute(&pool)
        .await?;
    seed_context_records(&app, &pool, c_7a, sem_active, emp_id).await?;
    assert_context_payload(&app, c_7a, emp_id, emp_user_id).await?;
    assert_context_clamping(&app, c_7a, sem_active).await
}

#[sqlx::test(migrations = "./migrations")]
async fn app_router_mounts_health_request_id_body_limit_and_classrooms_openapi(
    pool: PgPool,
) -> TestResult {
    let identity = Arc::new(StubIdentityPort::new());
    identity.grant("admin", &["classrooms.create"]).await;
    let state = AcademicState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: TEST_PROV_TOKEN.to_owned(),
        rollover_request_timeout: Duration::from_secs(60),
        identity: identity as Arc<dyn IdentityPort>,
        profile_lookup: Arc::new(MockProfileLookup::new()) as Arc<dyn ProfileLookupPort>,
        employee_lookup: Arc::new(MockEmployeeLookup::new()) as Arc<dyn EmployeeLookupPort>,
        student_lookup: Arc::new(MockStudentLookup::new()) as Arc<dyn StudentLookupPort>,
    };
    let router = build_router(state);

    let health_resp = router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/health")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(health_resp.status(), StatusCode::OK);
    assert!(health_resp.headers().contains_key("x-request-id"));

    let big_body = vec![b'a'; 1024 * 1024 + 64];
    let big_req = Request::builder()
        .method(Method::POST)
        .uri("/classrooms")
        .header("authorization", "Bearer admin")
        .header("content-type", "application/json")
        .body(Body::from(big_body))?;
    let big_resp = router.oneshot(big_req).await?;
    assert_eq!(big_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let _ = to_bytes(big_resp.into_body(), 64 * 1024).await?;

    let mut doc = utoipa::openapi::OpenApiBuilder::new().build();
    academic_service::modules::merge_openapi(&mut doc);
    let classroom_ops: usize = doc
        .paths
        .paths
        .iter()
        .filter(|(path, _)| path.starts_with("/classrooms"))
        .map(|(_, item)| {
            [&item.get, &item.post, &item.put, &item.patch, &item.delete]
                .into_iter()
                .filter(|op| op.is_some())
                .count()
        })
        .sum();
    assert_eq!(classroom_ops, 17);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classrooms_public_list_returns_empty_supervisors_when_no_semester_is_active(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_classroom_perms(&app).await;
    let year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let grade = insert_grade(&pool, 7, "VII").await?;
    let sem_inactive = insert_semester(&pool, year, "Ganjil", 1, false).await?;
    let classroom_id = insert_classroom(&pool, year, grade, "VII-A", None, 30, true).await?;
    let (emp_id, _) = seed_employee(&app, "198501", "guru.nonaktif", "Ustadz Nonaktif").await;
    sqlx::query(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3)",
    )
    .bind(classroom_id)
    .bind(emp_id)
    .bind(sem_inactive)
    .execute(&pool)
    .await?;

    let (st_list, body_list) = app.bearer(Method::GET, "/classrooms", "read", None).await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(body_list["data"][0]["classroomSupervisors"], json!([]));

    let (st_one, body_one) = app
        .bearer(
            Method::GET,
            &format!("/classrooms/{classroom_id}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_one, StatusCode::OK);
    assert_eq!(body_one["data"]["classroomSupervisors"], json!([]));
    assert_eq!(app.employee_lookup.call_count(), 0);
    assert_eq!(app.profile_lookup.call_count(), 0);
    Ok(())
}

async fn seed_deleted_join_context_rows(
    pool: &PgPool,
    classroom_id: Uuid,
    sem_active: Uuid,
    sem_deleted: Uuid,
    emp_id: Uuid,
) -> TestResult {
    let live_subj: Uuid =
        sqlx::query_scalar("INSERT INTO subjects (name) VALUES ('Fiqih') RETURNING id")
            .fetch_one(pool)
            .await?;
    let deleted_subj: Uuid = sqlx::query_scalar(
        "INSERT INTO subjects (name, deleted_at) VALUES ('Old Subject', now()) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         VALUES ($1, $2, $3, $4), ($1, $2, $5, $4), ($1, $2, $3, $6)",
    )
    .bind(emp_id)
    .bind(classroom_id)
    .bind(live_subj)
    .bind(sem_active)
    .bind(deleted_subj)
    .bind(sem_deleted)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3)",
    )
    .bind(classroom_id)
    .bind(emp_id)
    .bind(sem_deleted)
    .execute(pool)
    .await?;
    sqlx::query("INSERT INTO classroom_structures (classroom_id, semester_id) VALUES ($1, $2)")
        .bind(classroom_id)
        .bind(sem_deleted)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE semesters SET deleted_at = now() WHERE id = $1")
        .bind(sem_deleted)
        .execute(pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classrooms_context_excludes_soft_deleted_joined_subject_and_semester(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    let year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let grade = insert_grade(&pool, 7, "VII").await?;
    let sem_active = insert_semester(&pool, year, "Ganjil", 1, true).await?;
    let sem_deleted = insert_semester(&pool, year, "Genap", 2, false).await?;
    let classroom_id = insert_classroom(&pool, year, grade, "VII-A", None, 30, true).await?;
    let (emp_id, _) = seed_employee(&app, "199002", "guru.ctx", "Ustadz Ctx").await;
    seed_deleted_join_context_rows(&pool, classroom_id, sem_active, sem_deleted, emp_id).await?;

    let (st_live, body_live) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{classroom_id}/context?semesterId={sem_active}"),
            None,
        )
        .await?;
    assert_eq!(st_live, StatusCode::OK);
    assert_eq!(
        body_live["data"]["subjects"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        body_live["data"]["subjects"][0]["subject"]["name"],
        json!("Fiqih")
    );

    let (st_del, body_del) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{classroom_id}/context?semesterId={sem_deleted}"),
            None,
        )
        .await?;
    assert_eq!(st_del, StatusCode::OK);
    assert!(body_del["data"]["structure"].is_null());
    assert!(body_del["data"]["supervisor"].is_null());
    assert_eq!(body_del["data"]["subjects"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classrooms_supervises_returns_false_after_classroom_soft_delete(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_classroom_perms(&app).await;
    let year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let grade = insert_grade(&pool, 7, "VII").await?;
    let sem = insert_semester(&pool, year, "Ganjil", 1, true).await?;
    let classroom_id = insert_classroom(&pool, year, grade, "VII-A", None, 30, true).await?;
    let emp_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3)",
    )
    .bind(classroom_id)
    .bind(emp_id)
    .bind(sem)
    .execute(&pool)
    .await?;

    let check_uri = format!(
        "/classrooms/supervises?employeeId={emp_id}&classroomId={classroom_id}&semesterId={sem}"
    );
    let (st_before, body_before) = app.internal(Method::GET, &check_uri, None).await?;
    assert_eq!(st_before, StatusCode::OK);
    assert_eq!(body_before["data"]["supervises"], json!(true));

    let (st_del, _) = app
        .bearer(
            Method::DELETE,
            &format!("/classrooms/{classroom_id}"),
            "admin",
            None,
        )
        .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);

    let (st_after, body_after) = app.internal(Method::GET, &check_uri, None).await?;
    assert_eq!(st_after, StatusCode::OK);
    assert_eq!(body_after["data"]["supervises"], json!(false));
    Ok(())
}
