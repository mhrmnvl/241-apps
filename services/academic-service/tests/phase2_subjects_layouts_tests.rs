mod common;

use axum::http::{Method, StatusCode};
use common::semester_types::insert_semester_type;
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use academic_service::clients::employee_lookup::EmployeeRef;
use service_kit::profiles::NameProfile;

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
            .insert(NameProfile {
                avatar_storage_key: None,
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
    let type_id = insert_semester_type(pool, type_name, sequence).await?;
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
        .bearer(Method::GET, "/subjects?limit=100", "read", None)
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

    Ok(())
}

async fn assert_get_one_and_delete(app: &TestApp, fiqh_id: Uuid, mtk_id: Uuid) -> TestResult {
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
    let (refused, body) = app.bearer(Method::DELETE, &path, "delete", None).await?;
    assert_eq!(refused, StatusCode::CONFLICT);
    assert_eq!(body["data"]["dependent"], "TEACHING_ASSIGNMENTS");
    delete_and_recreate_unused_subject(app, mtk_id).await?;
    assert_eq!(app.employee_lookup.call_count(), employee_before);
    assert_eq!(app.profile_lookup.call_count(), prof_before);
    Ok(())
}

async fn delete_and_recreate_unused_subject(app: &TestApp, mtk_id: Uuid) -> TestResult {
    let path = format!("/subjects/{mtk_id}");
    let (st_del, _) = app.bearer(Method::DELETE, &path, "delete", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    let (st_missing, _) = app.bearer(Method::GET, &path, "read", None).await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);
    let _recreated = create_subject_ok(app, "Matematika Wajib", None).await?;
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
    assert_get_one_and_delete(&app, fiqh_id, mtk_id).await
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
    assert_eq!(count_for("/subject-layouts"), 2);
    assert_eq!(count_for("/subject-groups"), 5);
    assert!(doc.paths.paths.contains_key("/subjects"));
    assert!(doc.paths.paths.contains_key("/subjects/{id}"));
    assert!(doc.paths.paths.contains_key("/subjects/by-ids"));
    assert!(
        doc.paths
            .paths
            .contains_key("/subject-layouts/by-grade/{gradeId}")
    );
}
