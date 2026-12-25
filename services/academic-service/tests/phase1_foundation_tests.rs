mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct ActiveAcademicYearRef {
    id: Uuid,
    name: String,
}

async fn insert_semester_type(
    pool: &PgPool,
    name: &str,
    sequence: i32,
) -> Result<Uuid, sqlx::Error> {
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
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(year_id)
    .bind(type_id)
    .bind(is_active)
    .fetch_one(pool)
    .await
}

async fn seed_teaching_assignment(
    pool: &PgPool,
    year_id: Uuid,
    semester_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let grade_id: Uuid =
        sqlx::query_scalar("INSERT INTO grades (level, name) VALUES (7, 'VII') RETURNING id")
            .fetch_one(pool)
            .await?;
    let classroom_id: Uuid = sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, capacity) VALUES ($1, $2, 'VII-A', 32) RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .fetch_one(pool)
    .await?;
    let subject_id: Uuid =
        sqlx::query_scalar("INSERT INTO subjects (name) VALUES ('Matematika') RETURNING id")
            .fetch_one(pool)
            .await?;
    sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_one(pool)
    .await
}

fn data_uuid(body: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = body["data"]["id"].as_str().ok_or("missing data.id")?;
    Ok(Uuid::parse_str(raw)?)
}

async fn assert_settings_rejections(app: &TestApp) -> TestResult {
    let bad_payloads = [
        json!({ "weeklyHolidays": [7] }),
        json!({ "weeklyHolidays": [-1] }),
        json!({ "weeklyHolidays": [0, 0] }),
        json!({ "weeklyHolidays": [0, 1, 2, 3, 4, 5, 6, 0] }),
        json!({ "defaultPassingScore": 0 }),
        json!({ "defaultPassingScore": 101 }),
        json!({ "schoolName": "a".repeat(151) }),
        json!({ "schoolAddress": "b".repeat(401) }),
    ];
    for payload in bad_payloads {
        let (st, _) = app
            .bearer(Method::PATCH, "/academic-settings", "upd", Some(payload))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn assert_settings_summary_auth(app: &TestApp) -> TestResult {
    let (unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/academic-settings/summary",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (wrong, _) = send_json(
        &app.router,
        Method::GET,
        "/academic-settings/summary",
        None,
        Some("wrong"),
        None,
    )
    .await?;
    assert_eq!(wrong, StatusCode::UNAUTHORIZED);

    let (ok_st, summary) = app
        .internal(Method::GET, "/academic-settings/summary", None)
        .await?;
    assert_eq!(ok_st, StatusCode::OK);
    assert_eq!(summary["data"]["defaultPassingScore"], json!(80));
    assert_eq!(summary["data"]["weeklyHolidays"], json!([0, 5]));
    assert!(summary["data"]["schoolName"].is_null());
    assert!(summary["data"]["schoolAddress"].is_null());
    Ok(())
}

async fn assert_settings_missing_singleton(app: &TestApp, pool: &PgPool) -> TestResult {
    sqlx::query("DELETE FROM academic_settings")
        .execute(pool)
        .await?;
    let (empty_st, empty_body) = app
        .internal(Method::GET, "/academic-settings/summary", None)
        .await?;
    assert_eq!(empty_st, StatusCode::OK);
    assert!(empty_body["data"].is_null());

    let (nf_st, _) = app
        .bearer(Method::GET, "/academic-settings", "read", None)
        .await?;
    assert_eq!(nf_st, StatusCode::NOT_FOUND);
    Ok(())
}

async fn assert_settings_patch_flow(app: &TestApp) -> TestResult {
    let (st_forbid, _) = app
        .bearer(
            Method::PATCH,
            "/academic-settings",
            "read",
            Some(json!({ "defaultPassingScore": 80 })),
        )
        .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);

    let (st_set, set_body) = app
        .bearer(
            Method::PATCH,
            "/academic-settings",
            "upd",
            Some(json!({
                "weeklyHolidays": [0, 5],
                "defaultPassingScore": 80,
                "schoolName": "  MTs Persis 241  ",
                "schoolAddress": "  Jl. Raya Al-Ikhlash  "
            })),
        )
        .await?;
    assert_eq!(st_set, StatusCode::OK);
    assert_eq!(set_body["data"]["schoolName"], json!("MTs Persis 241"));
    assert_eq!(
        set_body["data"]["schoolAddress"],
        json!("Jl. Raya Al-Ikhlash")
    );
    assert_settings_patch_preserve_and_clear(app).await
}

async fn assert_settings_patch_preserve_and_clear(app: &TestApp) -> TestResult {
    let (st_keep, keep_body) = app
        .bearer(
            Method::PATCH,
            "/academic-settings",
            "upd",
            Some(json!({ "defaultPassingScore": 80 })),
        )
        .await?;
    assert_eq!(st_keep, StatusCode::OK);
    assert_eq!(keep_body["data"]["schoolName"], json!("MTs Persis 241"));

    let (st_clear, clear_body) = app
        .bearer(
            Method::PATCH,
            "/academic-settings",
            "upd",
            Some(json!({ "schoolName": "   ", "schoolAddress": " \t " })),
        )
        .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert!(clear_body["data"]["schoolName"].is_null());
    assert!(clear_body["data"]["schoolAddress"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_settings_get_patch_and_internal_summary(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    app.identity
        .grant("read", &["academic-settings.read"])
        .await;
    app.identity
        .grant(
            "upd",
            &["academic-settings.read", "academic-settings.update"],
        )
        .await;
    app.identity.grant("none", &[]).await;

    let (st_unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/academic-settings",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    let (st_forbid, _) = app
        .bearer(Method::GET, "/academic-settings", "none", None)
        .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);

    let (st_get, body) = app
        .bearer(Method::GET, "/academic-settings", "read", None)
        .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(body["data"]["weeklyHolidays"], json!([0]));
    assert_eq!(body["data"]["defaultPassingScore"], json!(75));
    assert!(body["data"]["schoolName"].is_null());
    assert!(body["data"]["schoolAddress"].is_null());

    assert_settings_patch_flow(&app).await?;
    assert_settings_rejections(&app).await?;
    assert_settings_summary_auth(&app).await?;
    assert_settings_missing_singleton(&app, &pool).await
}

async fn grant_academic_year_admin(app: &TestApp) {
    app.identity
        .grant(
            "ay",
            &[
                "academic-years.read",
                "academic-years.create",
                "academic-years.update",
                "academic-years.delete",
            ],
        )
        .await;
}

async fn assert_year_create_validation(app: &TestApp, year_b: Uuid) -> TestResult {
    for bad in [
        json!({ "name": "   ", "startYear": 2026 }),
        json!({ "name": "x".repeat(51), "startYear": 2026 }),
        json!({ "name": "1899/1900", "startYear": 1899 }),
        json!({ "name": "3000/3001", "startYear": 3000 }),
    ] {
        let (st, _) = app
            .bearer(Method::POST, "/academic-years", "ay", Some(bad))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (st_dup, _) = app
        .bearer(
            Method::POST,
            "/academic-years",
            "ay",
            Some(json!({ "name": "2026/2027", "startYear": 2026, "isActive": true })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_check, body_check) = app
        .bearer(
            Method::GET,
            &format!("/academic-years/{year_b}"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(st_check, StatusCode::OK);
    assert_eq!(body_check["data"]["isActive"], json!(true));
    Ok(())
}

async fn assert_year_patch_validation(app: &TestApp, year_b: Uuid) -> TestResult {
    let path = format!("/academic-years/{year_b}");
    let (st_unknown, _) = app
        .bearer(
            Method::PATCH,
            &path,
            "ay",
            Some(json!({ "isActive": false })),
        )
        .await?;
    assert_eq!(st_unknown, StatusCode::UNPROCESSABLE_ENTITY);

    let (st_patch, patched) = app
        .bearer(
            Method::PATCH,
            &path,
            "ay",
            Some(json!({ "name": "2026/2027 Rev", "startYear": 2027 })),
        )
        .await?;
    assert_eq!(st_patch, StatusCode::OK);
    assert_eq!(patched["data"]["name"], json!("2026/2027 Rev"));
    assert_eq!(patched["data"]["startYear"], json!(2027));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_create_active_deactivates_old_year_and_old_semesters(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_academic_year_admin(&app).await;

    let (st_a, body_a) = app
        .bearer(
            Method::POST,
            "/academic-years",
            "ay",
            Some(json!({ "name": "2025/2026", "startYear": 2025, "isActive": true })),
        )
        .await?;
    assert_eq!(st_a, StatusCode::CREATED);
    let year_a = data_uuid(&body_a)?;
    let sem_type = insert_semester_type(&pool, "Ganjil", 1).await?;
    let sem_a = insert_semester(&pool, year_a, sem_type, true).await?;

    let (st_b, body_b) = app
        .bearer(
            Method::POST,
            "/academic-years",
            "ay",
            Some(json!({ "name": "2026/2027", "startYear": 2026, "isActive": true })),
        )
        .await?;
    assert_eq!(st_b, StatusCode::CREATED);
    let year_b = data_uuid(&body_b)?;
    assert_eq!(body_b["data"]["isActive"], json!(true));

    let (st_get_a, get_a) = app
        .bearer(
            Method::GET,
            &format!("/academic-years/{year_a}"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(st_get_a, StatusCode::OK);
    assert_eq!(get_a["data"]["isActive"], json!(false));

    let sem_a_active: bool = sqlx::query_scalar("SELECT is_active FROM semesters WHERE id = $1")
        .bind(sem_a)
        .fetch_one(&pool)
        .await?;
    assert!(!sem_a_active);

    assert_year_create_validation(&app, year_b).await?;
    assert_year_patch_validation(&app, year_b).await
}

async fn assert_active_year_and_semester_invariant(
    pool: &PgPool,
    odd_type: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let active_years: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM academic_years WHERE is_active = true AND deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    assert_eq!(active_years.len(), 1);
    let winner = active_years[0];

    let active_sems: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT academic_year_id, type_id FROM semesters WHERE is_active = true AND deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    assert_eq!(active_sems.len(), 1);
    assert_eq!(active_sems[0], (winner, odd_type));
    Ok(winner)
}

async fn create_inactive_year(
    app: &TestApp,
    name: &str,
    start_year: i32,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = app
        .bearer(
            Method::POST,
            "/academic-years",
            "ay",
            Some(json!({ "name": name, "startYear": start_year })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    data_uuid(&body)
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_parallel_activate_keeps_single_active(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_academic_year_admin(&app).await;

    let year_a = create_inactive_year(&app, "2025/2026", 2025).await?;
    let year_b = create_inactive_year(&app, "2026/2027", 2026).await?;
    let year_empty = create_inactive_year(&app, "2027/2028", 2027).await?;

    let even = insert_semester_type(&pool, "Genap", 2).await?;
    let odd = insert_semester_type(&pool, "Ganjil", 1).await?;
    insert_semester(&pool, year_a, even, false).await?;
    insert_semester(&pool, year_a, odd, false).await?;
    insert_semester(&pool, year_b, even, false).await?;
    insert_semester(&pool, year_b, odd, false).await?;

    let path_a = format!("/academic-years/{year_a}/activate");
    let path_b = format!("/academic-years/{year_b}/activate");
    let (res_a, res_b) = tokio::join!(
        app.bearer(Method::PATCH, &path_a, "ay", None),
        app.bearer(Method::PATCH, &path_b, "ay", None),
    );
    assert_eq!(res_a?.0, StatusCode::OK);
    assert_eq!(res_b?.0, StatusCode::OK);

    let winner = assert_active_year_and_semester_invariant(&pool, odd).await?;
    let (idem_st, idem_body) = app
        .bearer(
            Method::PATCH,
            &format!("/academic-years/{winner}/activate"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(idem_st, StatusCode::OK);
    assert_eq!(idem_body["data"]["isActive"], json!(true));

    let (empty_st, _) = app
        .bearer(
            Method::PATCH,
            &format!("/academic-years/{year_empty}/activate"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(empty_st, StatusCode::OK);
    let active_sem_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM semesters WHERE is_active = true AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(active_sem_count, 0);
    Ok(())
}

async fn assert_delete_blocked_by_active_or_usage(
    app: &TestApp,
    pool: &PgPool,
    year_a: Uuid,
    year_b: Uuid,
    sem_b: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (del_active, _) = app
        .bearer(
            Method::DELETE,
            &format!("/academic-years/{year_a}"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(del_active, StatusCode::BAD_REQUEST);

    app.student_lookup.set_semester_enrollments(sem_b, 3).await;
    let (del_enrolled, del_enr_body) = app
        .bearer(
            Method::DELETE,
            &format!("/academic-years/{year_b}"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(del_enrolled, StatusCode::CONFLICT);
    assert_eq!(del_enr_body["code"], json!("ACADEMIC_YEAR_HAS_ENROLLMENTS"));

    app.student_lookup.set_semester_enrollments(sem_b, 0).await;
    let ta_id = seed_teaching_assignment(pool, year_b, sem_b).await?;
    let (del_ta, del_ta_body) = app
        .bearer(
            Method::DELETE,
            &format!("/academic-years/{year_b}"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(del_ta, StatusCode::CONFLICT);
    assert_eq!(
        del_ta_body["code"],
        json!("ACADEMIC_YEAR_HAS_TEACHING_ASSIGNMENTS")
    );
    Ok(ta_id)
}

async fn assert_delete_succeeds_and_allows_recreate(
    app: &TestApp,
    pool: &PgPool,
    year_b: Uuid,
    ta_id: Uuid,
) -> TestResult {
    sqlx::query("UPDATE teaching_assignments SET deleted_at = now() WHERE id = $1")
        .bind(ta_id)
        .execute(pool)
        .await?;
    let (del_ok, _) = app
        .bearer(
            Method::DELETE,
            &format!("/academic-years/{year_b}"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(del_ok, StatusCode::NO_CONTENT);

    let (recreate_st, recreate_body) = app
        .bearer(
            Method::POST,
            "/academic-years",
            "ay",
            Some(json!({ "name": "2026/2027", "startYear": 2026 })),
        )
        .await?;
    assert_eq!(recreate_st, StatusCode::CREATED);
    assert_ne!(data_uuid(&recreate_body)?, year_b);
    Ok(())
}

async fn assert_deactivate_only_active_and_enrollments(
    app: &TestApp,
    path_a: &str,
    sem_a: Uuid,
) -> TestResult {
    let before_only = app.student_lookup.call_count();
    let (deact_only, only_body) = app.bearer(Method::PATCH, path_a, "ay", None).await?;
    assert_eq!(deact_only, StatusCode::BAD_REQUEST);
    assert_eq!(app.student_lookup.call_count(), before_only + 1);
    assert_eq!(only_body["code"], json!("LAST_ACTIVE_ACADEMIC_YEAR"));

    app.student_lookup.set_semester_enrollments(sem_a, 5).await;
    let before_enr = app.student_lookup.call_count();
    let (deact_enr, enr_body) = app.bearer(Method::PATCH, path_a, "ay", None).await?;
    assert_eq!(deact_enr, StatusCode::CONFLICT);
    assert_eq!(app.student_lookup.call_count(), before_enr + 1);
    assert_eq!(enr_body["code"], json!("ACADEMIC_YEAR_HAS_ENROLLMENTS"));
    app.student_lookup.set_semester_enrollments(sem_a, 0).await;
    Ok(())
}

async fn assert_deactivate_guards(
    app: &TestApp,
    year_a: Uuid,
    year_b: Uuid,
    sem_a: Uuid,
) -> TestResult {
    let path_a = format!("/academic-years/{year_a}/deactivate");
    assert_deactivate_only_active_and_enrollments(app, &path_a, sem_a).await?;

    app.student_lookup.set_fail_503(true);
    let (deact_503, _) = app.bearer(Method::PATCH, &path_a, "ay", None).await?;
    assert_eq!(deact_503, StatusCode::SERVICE_UNAVAILABLE);
    app.student_lookup.set_fail_503(false);

    let before_idem = app.student_lookup.call_count();
    let (deact_idem, idem_body) = app
        .bearer(
            Method::PATCH,
            &format!("/academic-years/{year_b}/deactivate"),
            "ay",
            None,
        )
        .await?;
    assert_eq!(deact_idem, StatusCode::OK);
    assert_eq!(idem_body["data"]["isActive"], json!(false));
    assert_eq!(app.student_lookup.call_count(), before_idem);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_delete_and_deactivate_block_on_enrollments_or_only_active(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_academic_year_admin(&app).await;

    let (_, body_a) = app
        .bearer(
            Method::POST,
            "/academic-years",
            "ay",
            Some(json!({ "name": "2025/2026", "startYear": 2025, "isActive": true })),
        )
        .await?;
    let year_a = data_uuid(&body_a)?;
    let year_b = create_inactive_year(&app, "2026/2027", 2026).await?;

    let odd = insert_semester_type(&pool, "Ganjil", 1).await?;
    let sem_a = insert_semester(&pool, year_a, odd, true).await?;
    let sem_b = insert_semester(&pool, year_b, odd, false).await?;

    assert_deactivate_guards(&app, year_a, year_b, sem_a).await?;
    let ta_id =
        assert_delete_blocked_by_active_or_usage(&app, &pool, year_a, year_b, sem_b).await?;
    assert_delete_succeeds_and_allows_recreate(&app, &pool, year_b, ta_id).await
}

async fn assert_internal_by_ids(
    app: &TestApp,
    y2023: Uuid,
    y2025: Uuid,
    deleted_id: Uuid,
) -> TestResult {
    let (empty_st, empty_body) = app
        .internal(
            Method::POST,
            "/academic-years/by-ids",
            Some(json!({ "ids": [] })),
        )
        .await?;
    assert_eq!(empty_st, StatusCode::OK);
    assert_eq!(empty_body["data"], json!([]));

    let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    let (over_st, _) = app
        .internal(
            Method::POST,
            "/academic-years/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?;
    assert_eq!(over_st, StatusCode::BAD_REQUEST);

    let (by_ids_st, by_ids_body) = app
        .internal(
            Method::POST,
            "/academic-years/by-ids",
            Some(json!({ "ids": [y2023, y2025, deleted_id] })),
        )
        .await?;
    assert_eq!(by_ids_st, StatusCode::OK);
    let refs: Vec<ActiveAcademicYearRef> = serde_json::from_value(by_ids_body["data"].clone())?;
    assert_eq!(refs.len(), 2);
    Ok(())
}

async fn assert_internal_summary(app: &TestApp, y2025: Uuid, deleted_id: Uuid) -> TestResult {
    let (sum_st, sum_body) = app
        .internal(
            Method::GET,
            &format!("/academic-years/{y2025}/summary"),
            None,
        )
        .await?;
    assert_eq!(sum_st, StatusCode::OK);
    let summary: Option<ActiveAcademicYearRef> = serde_json::from_value(sum_body["data"].clone())?;
    assert_eq!(
        summary,
        Some(ActiveAcademicYearRef {
            id: y2025,
            name: "2025/2026".to_owned(),
        })
    );

    let (del_st, del_body) = app
        .internal(
            Method::GET,
            &format!("/academic-years/{deleted_id}/summary"),
            None,
        )
        .await?;
    assert_eq!(del_st, StatusCode::OK);
    assert!(del_body["data"].is_null());
    Ok(())
}

async fn assert_internal_active_and_lists(app: &TestApp, y2025: Uuid) -> TestResult {
    let (act_st, act_body) = app
        .internal(Method::GET, "/academic-years/active", None)
        .await?;
    assert_eq!(act_st, StatusCode::OK);
    let active_ref: Option<ActiveAcademicYearRef> =
        serde_json::from_value(act_body["data"].clone())?;
    assert_eq!(
        active_ref,
        Some(ActiveAcademicYearRef {
            id: y2025,
            name: "2025/2026".to_owned(),
        })
    );

    let (list_st, list_body) = app
        .internal(Method::GET, "/academic-years/list", None)
        .await?;
    assert_eq!(list_st, StatusCode::OK);
    let listed: Vec<ActiveAcademicYearRef> = serde_json::from_value(list_body["data"].clone())?;
    let names: Vec<&str> = listed.iter().map(|y| y.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["2025/2026", "2024/2025-A", "2024/2025-B", "2023/2024"]
    );

    let (pub_st, pub_body) = app
        .bearer(
            Method::GET,
            "/academic-years?search=2024&limit=500",
            "ay",
            None,
        )
        .await?;
    assert_eq!(pub_st, StatusCode::OK);
    assert_eq!(pub_body["meta"]["limit"], json!(100));
    assert_eq!(pub_body["meta"]["total"], json!(3));
    assert_eq!(pub_body["data"][0]["name"], json!("2023/2024"));
    assert_eq!(pub_body["data"][1]["name"], json!("2024/2025-A"));
    assert_eq!(pub_body["data"][2]["name"], json!("2024/2025-B"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_internal_list_sorted_start_year_desc_and_active_wire_compat(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_academic_year_admin(&app).await;

    let (unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/academic-years/active",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (none_st, none_body) = app
        .internal(Method::GET, "/academic-years/active", None)
        .await?;
    assert_eq!(none_st, StatusCode::OK);
    assert!(none_body["data"].is_null());

    let y2023: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2023/2024', 2023, false) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2024/2025-B', 2024, false), ('2024/2025-A', 2024, false)",
    )
    .execute(&pool)
    .await?;
    let y2025: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2025/2026', 2025, true) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let deleted_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active, deleted_at) VALUES ('2026/2027', 2026, false, now()) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    assert_internal_active_and_lists(&app, y2025).await?;
    assert_internal_by_ids(&app, y2023, y2025, deleted_id).await?;
    assert_internal_summary(&app, y2025, deleted_id).await
}

async fn assert_calendar_types_create_and_duplicates(
    app: &TestApp,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (forbid, _) = app
        .bearer(Method::GET, "/academic-calendar-types", "none", None)
        .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    let (too_long, _) = app
        .bearer(
            Method::POST,
            "/academic-calendar-types",
            "cal",
            Some(json!({ "name": "a".repeat(51) })),
        )
        .await?;
    assert_eq!(too_long, StatusCode::BAD_REQUEST);

    let (created_st, created_body) = app
        .bearer(
            Method::POST,
            "/academic-calendar-types",
            "cal",
            Some(json!({ "name": "  Libur Nasional  " })),
        )
        .await?;
    assert_eq!(created_st, StatusCode::CREATED);
    assert_eq!(created_body["data"]["name"], json!("Libur Nasional"));
    assert_eq!(created_body["data"]["isActive"], json!(true));

    let (dup_ci, _) = app
        .bearer(
            Method::POST,
            "/academic-calendar-types",
            "cal",
            Some(json!({ "name": "libur nasional" })),
        )
        .await?;
    assert_eq!(dup_ci, StatusCode::CONFLICT);
    data_uuid(&created_body)
}

async fn assert_calendar_types_update_delete_recreate(app: &TestApp, id: Uuid) -> TestResult {
    let (bad_q, _) = app
        .bearer(
            Method::GET,
            "/academic-calendar-types?isActive=invalid",
            "cal",
            None,
        )
        .await?;
    assert_eq!(bad_q, StatusCode::BAD_REQUEST);

    let path = format!("/academic-calendar-types/{id}");
    let (upd_st, upd_body) = app
        .bearer(
            Method::PATCH,
            &path,
            "cal",
            Some(json!({ "isActive": false })),
        )
        .await?;
    assert_eq!(upd_st, StatusCode::OK);
    assert_eq!(upd_body["data"]["isActive"], json!(false));

    let (get_st, get_body) = app.bearer(Method::GET, &path, "cal", None).await?;
    assert_eq!(get_st, StatusCode::OK);
    assert_eq!(get_body["data"]["isActive"], json!(false));

    let (del_st, _) = app.bearer(Method::DELETE, &path, "cal", None).await?;
    assert_eq!(del_st, StatusCode::NO_CONTENT);

    let (recreate_st, _) = app
        .bearer(
            Method::POST,
            "/academic-calendar-types",
            "cal",
            Some(json!({ "name": "Libur Nasional" })),
        )
        .await?;
    assert_eq!(recreate_st, StatusCode::CREATED);
    Ok(())
}

async fn assert_semester_types_create(app: &TestApp) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (forbid, _) = app
        .bearer(Method::GET, "/semester-types", "none", None)
        .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    let (bad_seq, _) = app
        .bearer(
            Method::POST,
            "/semester-types",
            "cal",
            Some(json!({ "code": "ODD", "name": "Bad", "sequence": 0 })),
        )
        .await?;
    assert_eq!(bad_seq, StatusCode::BAD_REQUEST);

    let (st_def, body_def) = app
        .bearer(
            Method::POST,
            "/semester-types",
            "cal",
            Some(json!({ "code": "EVEN", "name": "Pendek" })),
        )
        .await?;
    assert_eq!(st_def, StatusCode::CREATED);
    assert_eq!(body_def["data"]["sequence"], json!(99));

    let (st_one, body_one) = app
        .bearer(
            Method::POST,
            "/semester-types",
            "cal",
            Some(json!({ "code": "ODD", "name": "Ganjil", "sequence": 1 })),
        )
        .await?;
    assert_eq!(st_one, StatusCode::CREATED);
    assert_eq!(body_one["data"]["code"], json!("ODD"));

    let (second_odd, _) = app
        .bearer(
            Method::POST,
            "/semester-types",
            "cal",
            Some(json!({ "code": "ODD", "name": "Ganjil lain" })),
        )
        .await?;
    assert_eq!(second_odd, StatusCode::CONFLICT);

    let (unknown_code, _) = app
        .bearer(
            Method::POST,
            "/semester-types",
            "cal",
            Some(json!({ "code": "SHORT", "name": "Pendek" })),
        )
        .await?;
    assert_eq!(unknown_code, StatusCode::BAD_REQUEST);
    data_uuid(&body_one)
}

async fn assert_semester_types_list(app: &TestApp) -> TestResult {
    let (bad_q, _) = app
        .bearer(Method::GET, "/semester-types?isActive=invalid", "cal", None)
        .await?;
    assert_eq!(bad_q, StatusCode::BAD_REQUEST);

    let (list_st, list_body) = app
        .bearer(Method::GET, "/semester-types?isActive=true", "cal", None)
        .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["data"][0]["name"], json!("Ganjil"));
    assert_eq!(list_body["data"][1]["name"], json!("Pendek"));
    Ok(())
}

async fn assert_semester_types_update_and_delete_guard(
    app: &TestApp,
    pool: &PgPool,
    odd_id: Uuid,
) -> TestResult {
    let path = format!("/semester-types/{odd_id}");
    let (get_st, get_body) = app.bearer(Method::GET, &path, "cal", None).await?;
    assert_eq!(get_st, StatusCode::OK);
    assert_eq!(get_body["data"]["sequence"], json!(1));

    let (patch_st, patch_body) = app
        .bearer(
            Method::PATCH,
            &path,
            "cal",
            Some(json!({ "name": "Ganjil 1", "sequence": 2 })),
        )
        .await?;
    assert_eq!(patch_st, StatusCode::OK);
    assert_eq!(patch_body["data"]["name"], json!("Ganjil 1"));
    assert_eq!(patch_body["data"]["sequence"], json!(2));

    let year_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year) VALUES ('2025/2026', 2025) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let sem_id = insert_semester(pool, year_id, odd_id, false).await?;

    let (blocked_del, _) = app.bearer(Method::DELETE, &path, "cal", None).await?;
    assert_eq!(blocked_del, StatusCode::CONFLICT);

    sqlx::query("UPDATE semesters SET deleted_at = now() WHERE id = $1")
        .bind(sem_id)
        .execute(pool)
        .await?;
    let (ok_del, _) = app.bearer(Method::DELETE, &path, "cal", None).await?;
    assert_eq!(ok_del, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn calendar_types_and_semester_types_crud_and_guards(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    app.identity.grant("none", &[]).await;
    app.identity
        .grant(
            "cal",
            &[
                "academic-calendar-types.read",
                "academic-calendar-types.create",
                "academic-calendar-types.update",
                "academic-calendar-types.delete",
            ],
        )
        .await;

    let cal_id = assert_calendar_types_create_and_duplicates(&app).await?;
    assert_calendar_types_update_delete_recreate(&app, cal_id).await?;
    let odd_id = assert_semester_types_create(&app).await?;
    assert_semester_types_list(&app).await?;
    assert_semester_types_update_and_delete_guard(&app, &pool, odd_id).await
}

#[test]
fn phase1_foundation_openapi_registers_all_24_operations() {
    let mut doc = utoipa::openapi::OpenApiBuilder::new().build();
    academic_service::modules::merge_openapi(&mut doc);
    let prefixes = [
        "/academic-settings",
        "/academic-years",
        "/academic-calendar-types",
        "/semester-types",
    ];
    let op_count: usize = doc
        .paths
        .paths
        .iter()
        .filter(|(path, _)| prefixes.iter().any(|prefix| path.starts_with(prefix)))
        .map(|(_, item)| {
            [&item.get, &item.post, &item.put, &item.patch, &item.delete]
                .into_iter()
                .filter(|op| op.is_some())
                .count()
        })
        .sum();
    assert_eq!(op_count, 24);
}
