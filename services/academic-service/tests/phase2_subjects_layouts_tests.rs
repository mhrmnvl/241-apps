mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use academic_service::platform::employee_lookup::EmployeeRef;
use academic_service::platform::profile_lookup::ProfileSummary;

async fn grant_subject_perms(app: &TestApp) {
    app.identity.grant("read", &["subjects.read"]).await;
    app.identity.grant("create", &["subjects.create"]).await;
    app.identity.grant("update", &["subjects.update"]).await;
    app.identity.grant("delete", &["subjects.delete"]).await;
    app.identity.grant("none", &[]).await;
}

async fn seed_employee(
    app: &TestApp,
    nip: Option<&str>,
    profile_name: Option<&str>,
) -> (Uuid, Uuid) {
    let emp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    app.employee_lookup
        .insert(EmployeeRef {
            id: emp_id,
            user_id,
            nip: nip.map(str::to_owned),
        })
        .await;
    if let Some(name) = profile_name {
        app.profile_lookup
            .insert(ProfileSummary {
                user_id,
                username: format!("id-{emp_id}"),
                is_active: true,
                name: name.to_owned(),
            })
            .await;
    }
    (emp_id, user_id)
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

async fn insert_semester(
    pool: &PgPool,
    year_id: Uuid,
    type_name: &str,
    sequence: i32,
    active: bool,
) -> Result<Uuid, sqlx::Error> {
    let type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO semester_types (code, name, sequence)
         VALUES (CASE WHEN $2 % 2 = 1 THEN 'ODD' ELSE 'EVEN' END, $1, $2) RETURNING id",
    )
    .bind(type_name)
    .bind(sequence)
    .fetch_one(pool)
    .await?;
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(year_id)
    .bind(type_id)
    .bind(active)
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

async fn insert_classroom(
    pool: &PgPool,
    year_id: Uuid,
    grade_id: Uuid,
    code: &str,
    name: Option<&str>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, deleted_at)
         VALUES ($1, $2, $3, $4, 30, CASE WHEN $5 THEN now() ELSE NULL END) RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .bind(name)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_assignment(
    pool: &PgPool,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id, deleted_at)
         VALUES ($1, $2, $3, $4, CASE WHEN $5 THEN now() ELSE NULL END) RETURNING id",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

fn assert_record_dto_shape(data: &Value) {
    assert!(data.get("id").is_some());
    assert!(data.get("code").is_some());
    assert!(data.get("name").is_some());
    assert!(data.get("_count").is_none());
    assert!(data.get("teachingAssignments").is_none());
    assert!(data.get("description").is_none());
    assert!(data.get("isActive").is_none());
}

async fn create_subject_ok(
    app: &TestApp,
    name: &str,
    code: Option<&str>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = app
        .bearer(
            Method::POST,
            "/subjects",
            "create",
            Some(json!({ "name": name, "code": code })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_record_dto_shape(&body["data"]);
    Ok(serde_json::from_value(body["data"]["id"].clone())?)
}

async fn assert_subject_auth_and_create_guards(
    app: &TestApp,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (unauth, _) = send_json(&app.router, Method::GET, "/subjects", None, None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forbid, _) = app.bearer(Method::GET, "/subjects", "none", None).await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);
    let (bad_name, _) = app
        .bearer(
            Method::POST,
            "/subjects",
            "create",
            Some(json!({ "name": "   " })),
        )
        .await?;
    assert_eq!(bad_name, StatusCode::BAD_REQUEST);
    let (long_code, _) = app
        .bearer(
            Method::POST,
            "/subjects",
            "create",
            Some(json!({ "name": "Valid", "code": "X".repeat(21) })),
        )
        .await?;
    assert_eq!(long_code, StatusCode::BAD_REQUEST);
    let fiqh_id = create_subject_ok(app, "  Fiqih  ", Some("  FQH  ")).await?;
    let mtk_id = create_subject_ok(app, "Matematika", Some("   ")).await?;
    assert_subject_create_conflicts(app).await?;
    Ok((fiqh_id, mtk_id))
}

async fn assert_subject_create_conflicts(app: &TestApp) -> TestResult {
    let (dup_name, _) = app
        .bearer(
            Method::POST,
            "/subjects",
            "create",
            Some(json!({ "name": "Fiqih" })),
        )
        .await?;
    assert_eq!(dup_name, StatusCode::CONFLICT);
    let (dup_code, _) = app
        .bearer(
            Method::POST,
            "/subjects",
            "create",
            Some(json!({ "name": "Fiqih 2", "code": "FQH" })),
        )
        .await?;
    assert_eq!(dup_code, StatusCode::CONFLICT);
    Ok(())
}

async fn assert_patch_set_keep_conflict(app: &TestApp, mtk_id: Uuid) -> TestResult {
    let path = format!("/subjects/{mtk_id}");
    let (st_set, body_set) = app
        .bearer(
            Method::PATCH,
            &path,
            "update",
            Some(json!({ "code": "MTK" })),
        )
        .await?;
    assert_eq!(st_set, StatusCode::OK);
    assert_record_dto_shape(&body_set["data"]);
    assert_eq!(body_set["data"]["code"], json!("MTK"));

    let (st_keep, body_keep) = app
        .bearer(
            Method::PATCH,
            &path,
            "update",
            Some(json!({ "name": "Matematika Wajib" })),
        )
        .await?;
    assert_eq!(st_keep, StatusCode::OK);
    assert_eq!(body_keep["data"]["code"], json!("MTK"));

    let (st_dup, _) = app
        .bearer(
            Method::PATCH,
            &path,
            "update",
            Some(json!({ "code": "FQH" })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    Ok(())
}

async fn assert_patch_clear_and_blank(app: &TestApp, fiqh_id: Uuid, mtk_id: Uuid) -> TestResult {
    let (st_null, body_null) = app
        .bearer(
            Method::PATCH,
            &format!("/subjects/{mtk_id}"),
            "update",
            Some(json!({ "code": null })),
        )
        .await?;
    assert_eq!(st_null, StatusCode::OK);
    assert!(body_null["data"]["code"].is_null());

    let fiqh_path = format!("/subjects/{fiqh_id}");
    let (st_blank, body_blank) = app
        .bearer(
            Method::PATCH,
            &fiqh_path,
            "update",
            Some(json!({ "code": "   " })),
        )
        .await?;
    assert_eq!(st_blank, StatusCode::OK);
    assert!(body_blank["data"]["code"].is_null());

    let (st_restore, _) = app
        .bearer(
            Method::PATCH,
            &fiqh_path,
            "update",
            Some(json!({ "code": "FQH" })),
        )
        .await?;
    assert_eq!(st_restore, StatusCode::OK);
    Ok(())
}

async fn assert_enriched_list_and_search(
    app: &TestApp,
    fiqh_id: Uuid,
    mtk_id: Uuid,
    ta_a: Uuid,
    ta_b: Uuid,
) -> TestResult {
    let (st_list, body_list) = app
        .bearer(Method::GET, "/subjects?limit=250", "read", None)
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(body_list["meta"]["total"], json!(2));
    assert_eq!(body_list["meta"]["limit"], json!(100));
    assert_first_subject_assignments(&body_list["data"][0], fiqh_id, ta_a, ta_b);
    assert_eq!(body_list["data"][1]["id"], json!(mtk_id));
    assert_eq!(
        body_list["data"][1]["_count"]["teachingAssignments"],
        json!(0)
    );

    let (st_search, body_search) = app
        .bearer(Method::GET, "/subjects?search=fqh", "read", None)
        .await?;
    assert_eq!(st_search, StatusCode::OK);
    assert_eq!(body_search["meta"]["total"], json!(1));
    assert_eq!(body_search["data"][0]["id"], json!(fiqh_id));
    Ok(())
}

fn assert_first_subject_assignments(first: &Value, fiqh_id: Uuid, ta_a: Uuid, ta_b: Uuid) {
    assert_eq!(first["id"], json!(fiqh_id));
    assert_eq!(first["_count"]["teachingAssignments"], json!(2));
    assert_eq!(first["teachingAssignments"][0]["id"], json!(ta_a));
    assert_eq!(
        first["teachingAssignments"][0]["classroom"]["name"],
        json!("Al-Farabi")
    );
    assert_eq!(
        first["teachingAssignments"][0]["employee"],
        json!({ "nip": "198001", "user": { "profile": { "name": "Ustadz Hasan" } } })
    );
    assert_eq!(first["teachingAssignments"][1]["id"], json!(ta_b));
    assert_eq!(
        first["teachingAssignments"][1]["employee"],
        json!({ "nip": "198002", "user": null })
    );
}

async fn assert_internal_by_ids(app: &TestApp, fiqh_id: Uuid, mtk_id: Uuid) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::POST,
        "/subjects/by-ids",
        None,
        None,
        Some(json!({ "ids": [fiqh_id] })),
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    let (st_ids, body_ids) = app
        .internal(
            Method::POST,
            "/subjects/by-ids",
            Some(json!({ "ids": [fiqh_id, mtk_id, Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(st_ids, StatusCode::OK);
    assert_eq!(
        body_ids["data"],
        json!([
            { "id": fiqh_id, "name": "Fiqih", "code": "FQH" },
            { "id": mtk_id, "name": "Matematika Wajib", "code": null }
        ])
    );

    let (st_empty, body_empty) = app
        .internal(Method::POST, "/subjects/by-ids", Some(json!({ "ids": [] })))
        .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(body_empty["data"], json!([]));

    let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    let (st_over, _) = app
        .internal(
            Method::POST,
            "/subjects/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn assert_get_one_and_delete(app: &TestApp, fiqh_id: Uuid) -> TestResult {
    let path = format!("/subjects/{fiqh_id}");
    let (st_fetch, body_fetch) = app.bearer(Method::GET, &path, "read", None).await?;
    assert_eq!(st_fetch, StatusCode::OK);
    assert_eq!(
        body_fetch["data"]["_count"]["teachingAssignments"],
        json!(2)
    );
    assert!(body_fetch["data"].get("description").is_none());
    assert!(body_fetch["data"].get("isActive").is_none());

    let employee_before = app.employee_lookup.call_count();
    let prof_before = app.profile_lookup.call_count();
    let (st_del, _) = app.bearer(Method::DELETE, &path, "delete", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    assert_eq!(app.employee_lookup.call_count(), employee_before);
    assert_eq!(app.profile_lookup.call_count(), prof_before);

    let (st_missing, _) = app.bearer(Method::GET, &path, "read", None).await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);
    let _recreated = create_subject_ok(app, "Fiqih", Some("FQH")).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn subjects_crud_active_semester_enrichment_and_zero_write_overfetch(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_subject_perms(&app).await;
    let (fiqh_id, mtk_id) = assert_subject_auth_and_create_guards(&app).await?;
    assert_patch_set_keep_conflict(&app, mtk_id).await?;
    assert_patch_clear_and_blank(&app, fiqh_id, mtk_id).await?;
    assert_eq!(app.employee_lookup.call_count(), 0);
    assert_eq!(app.profile_lookup.call_count(), 0);

    let year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let sem_active = insert_semester(&pool, year, "Ganjil", 1, true).await?;
    let sem_inactive = insert_semester(&pool, year, "Genap", 2, false).await?;
    let grade = insert_grade(&pool, 7, "VII").await?;
    let c_b = insert_classroom(&pool, year, grade, "VII-B", Some("Ibnu Sina"), false).await?;
    let c_a = insert_classroom(&pool, year, grade, "VII-A", Some("Al-Farabi"), false).await?;
    let c_del = insert_classroom(&pool, year, grade, "VII-X", Some("Deleted"), true).await?;

    let (emp_1, _) = seed_employee(&app, Some("198001"), Some("Ustadz Hasan")).await;
    let (emp_2, _) = seed_employee(&app, Some("198002"), None).await;
    let ta_b = insert_assignment(&pool, emp_2, c_b, fiqh_id, sem_active, false).await?;
    let ta_a = insert_assignment(&pool, emp_1, c_a, fiqh_id, sem_active, false).await?;
    insert_assignment(&pool, emp_1, c_del, fiqh_id, sem_active, false).await?;
    insert_assignment(&pool, emp_1, c_b, fiqh_id, sem_active, true).await?;
    insert_assignment(&pool, emp_1, c_a, fiqh_id, sem_inactive, false).await?;

    assert_enriched_list_and_search(&app, fiqh_id, mtk_id, ta_a, ta_b).await?;
    assert_internal_by_ids(&app, fiqh_id, mtk_id).await?;
    assert_get_one_and_delete(&app, fiqh_id).await
}

#[sqlx::test(migrations = "./migrations")]
async fn subjects_no_active_semester_skips_upstream_and_fails_closed_when_active(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_subject_perms(&app).await;
    let subj_id = create_subject_ok(&app, "Aqidah", Some("AQD")).await?;
    let year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let sem_inactive = insert_semester(&pool, year, "Ganjil", 1, false).await?;
    let grade = insert_grade(&pool, 7, "VII").await?;
    let classroom = insert_classroom(&pool, year, grade, "VII-A", Some("Al-Farabi"), false).await?;
    let (emp_id, _) = seed_employee(&app, Some("198003"), Some("Ustadz Bilal")).await;
    insert_assignment(&pool, emp_id, classroom, subj_id, sem_inactive, false).await?;

    let (st_list, body_list) = app.bearer(Method::GET, "/subjects", "read", None).await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(
        body_list["data"][0]["_count"]["teachingAssignments"],
        json!(0)
    );
    assert_eq!(body_list["data"][0]["teachingAssignments"], json!([]));

    let (st_one, body_one) = app
        .bearer(Method::GET, &format!("/subjects/{subj_id}"), "read", None)
        .await?;
    assert_eq!(st_one, StatusCode::OK);
    assert_eq!(body_one["data"]["_count"]["teachingAssignments"], json!(0));
    assert_eq!(app.employee_lookup.call_count(), 0);
    assert_eq!(app.profile_lookup.call_count(), 0);

    sqlx::query("UPDATE semesters SET is_active = true WHERE id = $1")
        .bind(sem_inactive)
        .execute(&pool)
        .await?;
    app.employee_lookup.set_fail_503(true);
    let (st_503, _) = app.bearer(Method::GET, "/subjects", "read", None).await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

async fn assert_layout_validation_errors(
    app: &TestApp,
    grade_id: Uuid,
    s1: Uuid,
    s_deleted: Uuid,
) -> TestResult {
    let missing_uri = format!("/subject-layouts/{}", Uuid::new_v4());
    let (st_404, _) = app
        .bearer(
            Method::PUT,
            &missing_uri,
            "update",
            Some(json!({ "entries": [{ "subjectId": s1, "sortOrder": 0 }] })),
        )
        .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);

    let uri = format!("/subject-layouts/{grade_id}");
    let invalid_bodies = [
        json!({ "entries": [{ "subjectId": s1, "sortOrder": 0 }, { "subjectId": s1, "sortOrder": 1 }] }),
        json!({ "entries": [{ "subjectId": s_deleted, "sortOrder": 0 }] }),
        json!({ "entries": [{ "subjectId": s1, "sortOrder": -1 }] }),
        json!({ "entries": [{ "subjectId": s1, "parentLabel": "A".repeat(121), "sortOrder": 0 }] }),
    ];
    for payload in invalid_bodies {
        let (status, _) = app
            .bearer(Method::PUT, &uri, "update", Some(payload))
            .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn assert_layout_replace_and_read(
    app: &TestApp,
    grade_7: Uuid,
    s1: Uuid,
    s2: Uuid,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (st_save, body_save) = app
        .bearer(
            Method::PUT,
            &format!("/subject-layouts/{grade_7}"),
            "update",
            Some(json!({
                "entries": [
                    { "subjectId": s2, "parentLabel": "   ", "sortOrder": 2 },
                    { "subjectId": s1, "parentLabel": "  PAI  ", "sortOrder": 1 }
                ]
            })),
        )
        .await?;
    assert_eq!(st_save, StatusCode::OK);
    let expected = json!([
        { "subjectId": s1, "parentLabel": "PAI", "sortOrder": 1 },
        { "subjectId": s2, "parentLabel": null, "sortOrder": 2 }
    ]);
    assert_eq!(body_save["data"], expected);

    let (st_get, body_get) = app
        .bearer(
            Method::GET,
            &format!("/subject-layouts/{grade_7}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(body_get["data"], expected);

    let (st_int, body_int) = app
        .internal(
            Method::GET,
            &format!("/subject-layouts/by-grade/{grade_7}"),
            None,
        )
        .await?;
    assert_eq!(st_int, StatusCode::OK);
    assert_eq!(body_int["data"], expected);
    Ok(expected)
}

async fn assert_layout_rollback_and_clear(
    app: &TestApp,
    grade_7: Uuid,
    grade_8: Uuid,
    s1: Uuid,
    expected: &Value,
) -> TestResult {
    let g7_put = format!("/subject-layouts/{grade_7}");
    let g7_int = format!("/subject-layouts/by-grade/{grade_7}");
    let (st_other, _) = app
        .bearer(
            Method::PUT,
            &format!("/subject-layouts/{grade_8}"),
            "update",
            Some(json!({ "entries": [{ "subjectId": s1, "sortOrder": 0 }] })),
        )
        .await?;
    assert_eq!(st_other, StatusCode::OK);

    let bad_replace = json!({
        "entries": [
            { "subjectId": s1, "sortOrder": 0 },
            { "subjectId": Uuid::new_v4(), "sortOrder": 1 }
        ]
    });
    let (st_fail, _) = app
        .bearer(Method::PUT, &g7_put, "update", Some(bad_replace))
        .await?;
    assert_eq!(st_fail, StatusCode::BAD_REQUEST);
    let (_, body_after_fail) = app.internal(Method::GET, &g7_int, None).await?;
    assert_eq!(&body_after_fail["data"], expected);

    let (st_clear, body_clear) = app
        .bearer(
            Method::PUT,
            &g7_put,
            "update",
            Some(json!({ "entries": [] })),
        )
        .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert_eq!(body_clear["data"], json!([]));
    let (_, body_g8) = app
        .internal(
            Method::GET,
            &format!("/subject-layouts/by-grade/{grade_8}"),
            None,
        )
        .await?;
    assert_eq!(body_g8["data"].as_array().map(Vec::len), Some(1));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn subject_layouts_replace_validation_and_internal_lookup(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_subject_perms(&app).await;
    let grade_7 = insert_grade(&pool, 7, "VII").await?;
    let grade_8 = insert_grade(&pool, 8, "VIII").await?;
    let s1 = create_subject_ok(&app, "Al-Quran Hadits", Some("QHD")).await?;
    let s2 = create_subject_ok(&app, "Bahasa Arab", Some("BAR")).await?;
    let s_deleted = create_subject_ok(&app, "Mapel Hapus", None).await?;
    app.bearer(
        Method::DELETE,
        &format!("/subjects/{s_deleted}"),
        "delete",
        None,
    )
    .await?;

    let (unauth_int, _) = send_json(
        &app.router,
        Method::GET,
        &format!("/subject-layouts/by-grade/{grade_7}"),
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth_int, StatusCode::UNAUTHORIZED);

    let (st_unknown, body_unknown) = app
        .internal(
            Method::GET,
            &format!("/subject-layouts/by-grade/{}", Uuid::new_v4()),
            None,
        )
        .await?;
    assert_eq!(st_unknown, StatusCode::OK);
    assert_eq!(body_unknown["data"], json!([]));

    assert_layout_validation_errors(&app, grade_7, s1, s_deleted).await?;
    let expected = assert_layout_replace_and_read(&app, grade_7, s1, s2).await?;
    assert_layout_rollback_and_clear(&app, grade_7, grade_8, s1, &expected).await
}

#[test]
fn openapi_registers_subjects_and_subject_layouts_operations() {
    let mut doc = utoipa::openapi::OpenApiBuilder::new().build();
    academic_service::modules::merge_openapi(&mut doc);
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
    assert_eq!(count_for("/subjects"), 6);
    assert_eq!(count_for("/subject-layouts"), 3);
    assert!(doc.paths.paths.contains_key("/subjects"));
    assert!(doc.paths.paths.contains_key("/subjects/{id}"));
    assert!(doc.paths.paths.contains_key("/subjects/by-ids"));
    assert!(doc.paths.paths.contains_key("/subject-layouts/{gradeId}"));
    assert!(
        doc.paths
            .paths
            .contains_key("/subject-layouts/by-grade/{gradeId}")
    );
}
