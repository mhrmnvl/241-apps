mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn grant_curricula_perms(app: &TestApp) {
    app.identity
        .grant(
            "cur-all",
            &[
                "curricula.read",
                "curricula.create",
                "curricula.update",
                "curricula.delete",
            ],
        )
        .await;
    app.identity
        .grant(
            "cs-all",
            &[
                "curriculum-subjects.read",
                "curriculum-subjects.create",
                "curriculum-subjects.update",
                "curriculum-subjects.delete",
            ],
        )
        .await;
    app.identity.grant("none", &[]).await;
}

async fn insert_year(
    pool: &PgPool,
    name: &str,
    start_year: i32,
    active: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(start_year)
    .bind(active)
    .fetch_one(pool)
    .await
}

async fn insert_grade(
    pool: &PgPool,
    level: i32,
    name: &str,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO grades (level, name, deleted_at)
         VALUES ($1, $2, CASE WHEN $3 THEN now() ELSE NULL END) RETURNING id",
    )
    .bind(level)
    .bind(name)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_subject(
    pool: &PgPool,
    code: Option<&str>,
    name: &str,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO subjects (code, name, deleted_at)
         VALUES ($1, $2, CASE WHEN $3 THEN now() ELSE NULL END) RETURNING id",
    )
    .bind(code)
    .bind(name)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_grade_year(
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

async fn insert_cs_raw(
    pool: &PgPool,
    curriculum_id: Uuid,
    subject_id: Uuid,
    hours_per_week: i32,
    passing_score: i32,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO curriculum_subjects (curriculum_id, subject_id, hours_per_week, passing_score, deleted_at)
         VALUES ($1, $2, $3, $4, CASE WHEN $5 THEN now() ELSE NULL END) RETURNING id",
    )
    .bind(curriculum_id)
    .bind(subject_id)
    .bind(hours_per_week)
    .bind(passing_score)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn create_curriculum_ok(
    app: &TestApp,
    year_id: Uuid,
    name: &str,
    is_active: Option<bool>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let payload = match is_active {
        Some(active) => json!({ "academicYearId": year_id, "name": name, "isActive": active }),
        None => json!({ "academicYearId": year_id, "name": name }),
    };
    let (st, body) = app
        .bearer(Method::POST, "/curricula", "cur-all", Some(payload))
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    Ok(serde_json::from_value(body["data"]["id"].clone())?)
}

async fn assert_curricula_auth_and_validation(app: &TestApp, year_id: Uuid) -> TestResult {
    let (unauth, _) = send_json(&app.router, Method::GET, "/curricula", None, None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forbid, _) = app.bearer(Method::GET, "/curricula", "none", None).await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);
    let invalid = [
        json!({ "academicYearId": year_id, "name": "   " }),
        json!({ "academicYearId": year_id, "name": "K".repeat(101) }),
    ];
    for payload in invalid {
        let (st, _) = app
            .bearer(Method::POST, "/curricula", "cur-all", Some(payload))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    let (missing_year, _) = app
        .bearer(
            Method::POST,
            "/curricula",
            "cur-all",
            Some(json!({ "academicYearId": Uuid::new_v4(), "name": "Merdeka" })),
        )
        .await?;
    assert_eq!(missing_year, StatusCode::NOT_FOUND);
    let (bad_bool, _) = app
        .bearer(Method::GET, "/curricula?isActive=yes", "cur-all", None)
        .await?;
    assert_eq!(bad_bool, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn assert_curricula_list_active_and_override(
    app: &TestApp,
    y_old: Uuid,
    y_active: Uuid,
    cur_active: Uuid,
) -> TestResult {
    let (st_def, body_def) = app
        .bearer(Method::GET, "/curricula", "cur-all", None)
        .await?;
    assert_eq!(st_def, StatusCode::OK);
    assert_eq!(body_def["meta"]["total"], json!(1));
    assert_eq!(body_def["data"][0]["id"], json!(cur_active));
    assert_eq!(
        body_def["data"][0]["academicYear"],
        json!({ "id": y_active, "name": "2025/2026", "isActive": true })
    );
    assert_eq!(
        body_def["data"][0]["_count"],
        json!({ "gradeAcademicYears": 1 })
    );
    let (st_ovr, body_ovr) = app
        .bearer(
            Method::GET,
            &format!("/curricula?academicYearId={y_old}&search=merd&isActive=false"),
            "cur-all",
            None,
        )
        .await?;
    assert_eq!(st_ovr, StatusCode::OK);
    assert_eq!(body_ovr["meta"]["total"], json!(1));
    assert_eq!(body_ovr["data"][0]["academicYearId"], json!(y_old));
    Ok(())
}

async fn assert_curricula_list_without_active_year(
    app: &TestApp,
    pool: &PgPool,
    y_old: Uuid,
    y_active: Uuid,
) -> TestResult {
    sqlx::query("UPDATE academic_years SET is_active = false WHERE id = $1")
        .bind(y_active)
        .execute(pool)
        .await?;
    let (st_all, body_all) = app
        .bearer(Method::GET, "/curricula", "cur-all", None)
        .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(body_all["meta"]["total"], json!(2));
    assert_eq!(body_all["data"][0]["academicYearId"], json!(y_active));
    assert_eq!(body_all["data"][1]["academicYearId"], json!(y_old));
    Ok(())
}

async fn assert_curriculum_detail_subjects(
    app: &TestApp,
    pool: &PgPool,
    cur_active: Uuid,
) -> TestResult {
    let sub_math = insert_subject(pool, Some("MTK"), "Matematika", false).await?;
    let sub_fiqh = insert_subject(pool, Some("FQH"), "Fiqih", false).await?;
    let sub_removed = insert_subject(pool, Some("DEL"), "Terhapus", true).await?;
    let cs_math = insert_cs_raw(pool, cur_active, sub_math, 4, 78, false).await?;
    let cs_fiqh = insert_cs_raw(pool, cur_active, sub_fiqh, 2, 75, false).await?;
    insert_cs_raw(pool, cur_active, sub_removed, 2, 75, false).await?;

    let (st_get, body_get) = app
        .bearer(
            Method::GET,
            &format!("/curricula/{cur_active}"),
            "cur-all",
            None,
        )
        .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(
        body_get["data"]["curriculumSubjects"],
        json!([
            {
                "id": cs_fiqh,
                "curriculumId": cur_active,
                "subjectId": sub_fiqh,
                "hoursPerWeek": 2,
                "passingScore": 75,
                "subject": { "id": sub_fiqh, "code": "FQH", "name": "Fiqih" }
            },
            {
                "id": cs_math,
                "curriculumId": cur_active,
                "subjectId": sub_math,
                "hoursPerWeek": 4,
                "passingScore": 78,
                "subject": { "id": sub_math, "code": "MTK", "name": "Matematika" }
            }
        ])
    );
    Ok(())
}

async fn assert_curriculum_patch(
    app: &TestApp,
    y_active: Uuid,
    cur_active: Uuid,
    cur_other: Uuid,
) -> TestResult {
    let path = format!("/curricula/{cur_active}");
    let (st_self, body_self) = app
        .bearer(
            Method::PATCH,
            &path,
            "cur-all",
            Some(json!({ "name": "kurikulum merdeka", "isActive": false })),
        )
        .await?;
    assert_eq!(st_self, StatusCode::OK);
    assert_eq!(body_self["data"]["name"], json!("kurikulum merdeka"));
    assert_eq!(body_self["data"]["isActive"], json!(false));

    let (st_bad_year, _) = app
        .bearer(
            Method::PATCH,
            &path,
            "cur-all",
            Some(json!({ "academicYearId": Uuid::new_v4() })),
        )
        .await?;
    assert_eq!(st_bad_year, StatusCode::NOT_FOUND);

    let (st_conflict, _) = app
        .bearer(
            Method::PATCH,
            &format!("/curricula/{cur_other}"),
            "cur-all",
            Some(json!({ "academicYearId": y_active, "name": "KURIKULUM MERDEKA" })),
        )
        .await?;
    assert_eq!(st_conflict, StatusCode::CONFLICT);
    Ok(())
}

async fn assert_curriculum_delete_and_recreate(
    app: &TestApp,
    y_active: Uuid,
    cur_active: Uuid,
) -> TestResult {
    let path = format!("/curricula/{cur_active}");
    let (st_removed, _) = app.bearer(Method::DELETE, &path, "cur-all", None).await?;
    assert_eq!(st_removed, StatusCode::NO_CONTENT);
    let (st_again, _) = app.bearer(Method::DELETE, &path, "cur-all", None).await?;
    assert_eq!(st_again, StatusCode::NOT_FOUND);
    let (st_missing, _) = app.bearer(Method::GET, &path, "cur-all", None).await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);
    let _recreated = create_curriculum_ok(app, y_active, "Kurikulum Merdeka", None).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn curricula_crud_per_year_case_insensitive_unique_and_grade_count(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_curricula_perms(&app).await;
    let y_old = insert_year(&pool, "2024/2025", 2024, false).await?;
    let y_active = insert_year(&pool, "2025/2026", 2025, true).await?;
    assert_curricula_auth_and_validation(&app, y_active).await?;

    let cur_active = create_curriculum_ok(&app, y_active, "  Kurikulum Merdeka  ", None).await?;
    let cur_old = create_curriculum_ok(&app, y_old, "Kurikulum Merdeka", Some(false)).await?;
    let duplicate = json!({ "academicYearId": y_active, "name": "KURIKULUM MERDEKA" });
    let (dup_ci, _) = app
        .bearer(Method::POST, "/curricula", "cur-all", Some(duplicate))
        .await?;
    assert_eq!(dup_ci, StatusCode::CONFLICT);

    let g_live = insert_grade(&pool, 7, "VII", false).await?;
    let g_deleted = insert_grade(&pool, 8, "VIII", true).await?;
    insert_grade_year(&pool, g_live, y_active, cur_active).await?;
    insert_grade_year(&pool, g_deleted, y_active, cur_active).await?;

    assert_curricula_list_active_and_override(&app, y_old, y_active, cur_active).await?;
    assert_curricula_list_without_active_year(&app, &pool, y_old, y_active).await?;
    assert_curriculum_detail_subjects(&app, &pool, cur_active).await?;
    assert_curriculum_patch(&app, y_active, cur_active, cur_old).await?;
    assert_curriculum_delete_and_recreate(&app, y_old, cur_old).await
}

fn assert_cs_shape(data: &Value) {
    assert!(data.get("curriculum").is_some());
    assert!(data.get("subject").is_some());
    assert!(data.get("curriculaId").is_none());
    assert!(data.get("gradeId").is_none());
    assert!(data.get("grade").is_none());
    assert!(data.get("weeklyHours").is_none());
}

async fn assert_cs_auth_and_ranges(
    app: &TestApp,
    cur_id: Uuid,
    sub_id: Uuid,
    removed_sub: Uuid,
) -> TestResult {
    let (unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/curriculum-subjects",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forbid, _) = app
        .bearer(Method::GET, "/curriculum-subjects", "none", None)
        .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);
    let invalid = [
        json!({ "curriculumId": cur_id, "subjectId": sub_id, "hoursPerWeek": 0 }),
        json!({ "curriculumId": cur_id, "subjectId": sub_id, "hoursPerWeek": 11 }),
        json!({ "curriculumId": cur_id, "subjectId": sub_id, "passingScore": -1 }),
        json!({ "curriculumId": cur_id, "subjectId": sub_id, "passingScore": 101 }),
    ];
    for payload in invalid {
        let (st, _) = app
            .bearer(
                Method::POST,
                "/curriculum-subjects",
                "cs-all",
                Some(payload),
            )
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    let (st_missing, _) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects",
            "cs-all",
            Some(json!({ "curriculumId": cur_id, "subjectId": removed_sub })),
        )
        .await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);
    Ok(())
}

async fn assert_cs_create_delete_restore(
    app: &TestApp,
    cur_id: Uuid,
    sub_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let base = json!({ "curriculumId": cur_id, "subjectId": sub_id });
    let (st_create, body_create) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects",
            "cs-all",
            Some(base.clone()),
        )
        .await?;
    assert_eq!(st_create, StatusCode::CREATED);
    assert_cs_shape(&body_create["data"]);
    assert_eq!(body_create["data"]["hoursPerWeek"], json!(2));
    assert_eq!(body_create["data"]["passingScore"], json!(75));
    let cs_id: Uuid = serde_json::from_value(body_create["data"]["id"].clone())?;

    let (st_dup, _) = app
        .bearer(Method::POST, "/curriculum-subjects", "cs-all", Some(base))
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    let (st_removed, _) = app
        .bearer(
            Method::DELETE,
            &format!("/curriculum-subjects/{cs_id}"),
            "cs-all",
            None,
        )
        .await?;
    assert_eq!(st_removed, StatusCode::NO_CONTENT);

    let restored_body = json!({
        "curriculumId": cur_id,
        "subjectId": sub_id,
        "hoursPerWeek": 6,
        "passingScore": 82
    });
    let (st_restore, body_restore) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects",
            "cs-all",
            Some(restored_body),
        )
        .await?;
    assert_eq!(st_restore, StatusCode::CREATED);
    assert_eq!(body_restore["data"]["id"], json!(cs_id));
    assert_eq!(body_restore["data"]["hoursPerWeek"], json!(6));
    assert_eq!(body_restore["data"]["passingScore"], json!(82));
    Ok(cs_id)
}

async fn assert_cs_patch_guards(
    app: &TestApp,
    cur_id: Uuid,
    cs_a: Uuid,
    sub_math: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let path_a = format!("/curriculum-subjects/{cs_a}");
    let (st_self, body_self) = app
        .bearer(
            Method::PATCH,
            &path_a,
            "cs-all",
            Some(json!({ "passingScore": 85, "hoursPerWeek": 5 })),
        )
        .await?;
    assert_eq!(st_self, StatusCode::OK);
    assert_eq!(body_self["data"]["passingScore"], json!(85));
    assert_eq!(body_self["data"]["hoursPerWeek"], json!(5));
    assert_cs_shape(&body_self["data"]);

    let (st_bad, _) = app
        .bearer(
            Method::PATCH,
            &path_a,
            "cs-all",
            Some(json!({ "passingScore": 101 })),
        )
        .await?;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);

    let (st_create_b, body_b) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects",
            "cs-all",
            Some(json!({
                "curriculumId": cur_id,
                "subjectId": sub_math,
                "hoursPerWeek": 3,
                "passingScore": 70
            })),
        )
        .await?;
    assert_eq!(st_create_b, StatusCode::CREATED);
    let cs_b: Uuid = serde_json::from_value(body_b["data"]["id"].clone())?;

    let (st_conflict, _) = app
        .bearer(
            Method::PATCH,
            &path_a,
            "cs-all",
            Some(json!({ "subjectId": sub_math })),
        )
        .await?;
    assert_eq!(st_conflict, StatusCode::CONFLICT);
    Ok(cs_b)
}

async fn assert_cs_list_and_get(
    app: &TestApp,
    cur_id: Uuid,
    year_id: Uuid,
    cs_a: Uuid,
    cs_b: Uuid,
    sub_math: Uuid,
) -> TestResult {
    let (st_list, body_list) = app
        .bearer(
            Method::GET,
            &format!("/curriculum-subjects?curriculumId={cur_id}"),
            "cs-all",
            None,
        )
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(body_list["meta"]["total"], json!(2));
    assert_cs_shape(&body_list["data"][0]);
    assert_eq!(
        body_list["data"][0]["curriculum"],
        json!({
            "id": cur_id,
            "academicYearId": year_id,
            "name": "K-Merdeka",
            "isActive": true
        })
    );
    assert_eq!(body_list["data"][0]["id"], json!(cs_a));
    assert_eq!(body_list["data"][1]["id"], json!(cs_b));

    let (st_sub, body_sub) = app
        .bearer(
            Method::GET,
            &format!("/curriculum-subjects?subjectId={sub_math}"),
            "cs-all",
            None,
        )
        .await?;
    assert_eq!(st_sub, StatusCode::OK);
    assert_eq!(body_sub["meta"]["total"], json!(1));
    assert_eq!(body_sub["data"][0]["id"], json!(cs_b));

    let (st_one, body_one) = app
        .bearer(
            Method::GET,
            &format!("/curriculum-subjects/{cs_a}"),
            "cs-all",
            None,
        )
        .await?;
    assert_eq!(st_one, StatusCode::OK);
    assert_eq!(body_one["data"]["passingScore"], json!(85));
    Ok(())
}

async fn assert_cs_bulk_validation(
    app: &TestApp,
    pool: &PgPool,
    cur_id: Uuid,
    sub_c: Uuid,
) -> TestResult {
    let (st_empty, _) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects/bulk",
            "cs-all",
            Some(json!({ "items": [] })),
        )
        .await?;
    assert_eq!(st_empty, StatusCode::BAD_REQUEST);

    let over_items: Vec<Value> = (0..501)
        .map(|_| json!({ "curriculumId": cur_id, "subjectId": sub_c }))
        .collect();
    let (st_over, _) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects/bulk",
            "cs-all",
            Some(json!({ "items": over_items })),
        )
        .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);

    let (st_bad_ref, _) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects/bulk",
            "cs-all",
            Some(json!({
                "items": [
                    { "curriculumId": cur_id, "subjectId": sub_c, "hoursPerWeek": 3, "passingScore": 76 },
                    { "curriculumId": cur_id, "subjectId": Uuid::new_v4(), "hoursPerWeek": 2, "passingScore": 75 }
                ]
            })),
        )
        .await?;
    assert_eq!(st_bad_ref, StatusCode::NOT_FOUND);
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM curriculum_subjects WHERE curriculum_id = $1 AND subject_id = $2",
    )
    .bind(cur_id)
    .bind(sub_c)
    .fetch_one(pool)
    .await?;
    assert_eq!(count, 0);
    Ok(())
}

async fn assert_cs_bulk_execute(
    app: &TestApp,
    pool: &PgPool,
    cur_id: Uuid,
    sub_a: Uuid,
    sub_c: Uuid,
    sub_d: Uuid,
) -> TestResult {
    let soft_id = insert_cs_raw(pool, cur_id, sub_c, 2, 60, true).await?;
    let (st_bulk, body_bulk) = app
        .bearer(
            Method::POST,
            "/curriculum-subjects/bulk",
            "cs-all",
            Some(json!({
                "items": [
                    { "curriculumId": cur_id, "subjectId": sub_a, "hoursPerWeek": 4, "passingScore": 90 },
                    { "curriculumId": cur_id, "subjectId": sub_c, "hoursPerWeek": 4, "passingScore": 80 },
                    { "curriculumId": cur_id, "subjectId": sub_d, "hoursPerWeek": 3, "passingScore": 77 },
                    { "curriculumId": cur_id, "subjectId": sub_d, "hoursPerWeek": 5, "passingScore": 88 }
                ]
            })),
        )
        .await?;
    assert_eq!(st_bulk, StatusCode::CREATED);
    assert_eq!(body_bulk["data"], json!({ "created": 2, "skipped": 2 }));

    let (st_restored, body_restored) = app
        .bearer(
            Method::GET,
            &format!("/curriculum-subjects/{soft_id}"),
            "cs-all",
            None,
        )
        .await?;
    assert_eq!(st_restored, StatusCode::OK);
    assert_eq!(body_restored["data"]["hoursPerWeek"], json!(4));
    assert_eq!(body_restored["data"]["passingScore"], json!(80));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn curriculum_subjects_crud_bulk_restore_and_exclude_id_fix(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_curricula_perms(&app).await;
    let year_id = insert_year(&pool, "2025/2026", 2025, true).await?;
    let cur_id = create_curriculum_ok(&app, year_id, "K-Merdeka", None).await?;
    let sub_a = insert_subject(&pool, Some("BAR"), "Bahasa Arab", false).await?;
    let sub_math = insert_subject(&pool, Some("MTK"), "Matematika", false).await?;
    let sub_c = insert_subject(&pool, Some("IPA"), "Ilmu Pengetahuan Alam", false).await?;
    let sub_d = insert_subject(&pool, Some("IPS"), "Ilmu Pengetahuan Sosial", false).await?;
    let removed_sub = insert_subject(&pool, Some("DEL"), "Mapel Hapus", true).await?;

    assert_cs_auth_and_ranges(&app, cur_id, sub_a, removed_sub).await?;
    let cs_a = assert_cs_create_delete_restore(&app, cur_id, sub_a).await?;
    let cs_b = assert_cs_patch_guards(&app, cur_id, cs_a, sub_math).await?;
    assert_cs_list_and_get(&app, cur_id, year_id, cs_a, cs_b, sub_math).await?;
    assert_cs_bulk_validation(&app, &pool, cur_id, sub_c).await?;
    assert_cs_bulk_execute(&app, &pool, cur_id, sub_a, sub_c, sub_d).await
}

async fn assert_passing_scores_guards(app: &TestApp) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::POST,
        "/curriculum-subjects/passing-scores",
        None,
        None,
        Some(json!({ "queries": [] })),
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_empty, body_empty) = app
        .internal(
            Method::POST,
            "/curriculum-subjects/passing-scores",
            Some(json!({ "queries": [] })),
        )
        .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(body_empty["data"], json!([]));
    let too_many: Vec<Value> = (0..501)
        .map(|_| {
            json!({
                "gradeId": Uuid::new_v4(),
                "academicYearId": Uuid::new_v4(),
                "subjectId": Uuid::new_v4()
            })
        })
        .collect();
    let (st_over, _) = app
        .internal(
            Method::POST,
            "/curriculum-subjects/passing-scores",
            Some(json!({ "queries": too_many })),
        )
        .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn passing_scores_internal_resolves_grade_year_subject_triples(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    assert_passing_scores_guards(&app).await?;

    let year_id = insert_year(&pool, "2025/2026", 2025, true).await?;
    let g7 = insert_grade(&pool, 7, "VII", false).await?;
    let g8_del = insert_grade(&pool, 8, "VIII", true).await?;
    let g9 = insert_grade(&pool, 9, "IX", false).await?;
    let s1 = insert_subject(&pool, Some("MTK"), "Matematika", false).await?;
    let s2 = insert_subject(&pool, Some("FQH"), "Fiqih", false).await?;
    let removed_sub = insert_subject(&pool, Some("DEL"), "Terhapus", true).await?;

    let cur_live: Uuid = sqlx::query_scalar(
        "INSERT INTO curricula (academic_year_id, name) VALUES ($1, 'Merdeka') RETURNING id",
    )
    .bind(year_id)
    .fetch_one(&pool)
    .await?;
    let cur_del: Uuid = sqlx::query_scalar(
        "INSERT INTO curricula (academic_year_id, name, deleted_at)
         VALUES ($1, 'Lama', now()) RETURNING id",
    )
    .bind(year_id)
    .fetch_one(&pool)
    .await?;
    insert_grade_year(&pool, g7, year_id, cur_live).await?;
    insert_grade_year(&pool, g8_del, year_id, cur_live).await?;
    insert_grade_year(&pool, g9, year_id, cur_del).await?;

    insert_cs_raw(&pool, cur_live, s1, 4, 78, false).await?;
    insert_cs_raw(&pool, cur_live, removed_sub, 2, 82, false).await?;
    insert_cs_raw(&pool, cur_live, s2, 2, 70, true).await?;
    insert_cs_raw(&pool, cur_del, s1, 4, 80, false).await?;

    let (st_res, body_res) = app
        .internal(
            Method::POST,
            "/curriculum-subjects/passing-scores",
            Some(json!({
                "queries": [
                    { "gradeId": g7, "academicYearId": year_id, "subjectId": s1 },
                    { "gradeId": g7, "academicYearId": year_id, "subjectId": s2 },
                    { "gradeId": g7, "academicYearId": year_id, "subjectId": removed_sub },
                    { "gradeId": g8_del, "academicYearId": year_id, "subjectId": s1 },
                    { "gradeId": g9, "academicYearId": year_id, "subjectId": s1 },
                    { "gradeId": Uuid::new_v4(), "academicYearId": year_id, "subjectId": s1 }
                ]
            })),
        )
        .await?;
    assert_eq!(st_res, StatusCode::OK);
    assert_eq!(
        body_res["data"],
        json!([
            {
                "gradeId": g7,
                "academicYearId": year_id,
                "subjectId": s1,
                "passingScore": 78
            }
        ])
    );
    Ok(())
}

#[test]
fn openapi_registers_curricula_and_curriculum_subjects_operations() {
    let doc = academic_service::openapi::build_openapi_document();
    let count_for = |prefix: &str| -> usize {
        doc.paths
            .paths
            .iter()
            .filter(|(path, _)| path.starts_with(prefix))
            .map(|(_, item)| {
                [&item.get, &item.post, &item.put, &item.patch, &item.delete]
                    .into_iter()
                    .filter(|op| op.is_some())
                    .count()
            })
            .sum()
    };
    assert_eq!(count_for("/curricula"), 5);
    assert!(doc.paths.paths.contains_key("/curricula"));
    assert!(doc.paths.paths.contains_key("/curricula/{id}"));
    assert!(doc.paths.paths.contains_key("/curriculum-subjects"));
    let bulk = &doc.paths.paths["/curriculum-subjects/bulk"];
    assert!(bulk.post.is_some());
    assert!(bulk.patch.as_ref().is_some_and(|operation| {
        ["200", "403", "404", "409"]
            .iter()
            .all(|status| operation.responses.responses.contains_key(*status))
    }));
    assert!(doc.paths.paths["/curriculum-subjects/{id}"].patch.is_some());
    assert!(
        doc.paths
            .paths
            .contains_key("/curriculum-subjects/passing-scores")
    );
}
