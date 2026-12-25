mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use academic_service::platform::employee_lookup::EmployeeRef;
use academic_service::platform::profile_lookup::ProfileSummary;
use academic_service::platform::student_lookup::StudentRef;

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
        "INSERT INTO semester_types (code, name, sequence)
         VALUES (CASE WHEN $2 % 2 = 1 THEN 'ODD' ELSE 'EVEN' END, $1, $2) RETURNING id",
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
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active)
         VALUES ($1, $2, $3, $4, 30, true) RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .bind(name)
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

async fn assert_supervisor_auth(
    app: &TestApp,
    c1: Uuid,
    sem_active: Uuid,
    emp1: Uuid,
) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/classroom-supervisors",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_forbid, _) = app
        .bearer(Method::GET, "/classroom-supervisors", "none", None)
        .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);
    let (st_no_create, _) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "read",
            Some(json!({ "classroomId": c1, "employeeId": emp1, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st_no_create, StatusCode::FORBIDDEN);
    Ok(())
}

async fn assert_supervisor_employee_and_fk_guards(
    app: &TestApp,
    c1: Uuid,
    sem_active: Uuid,
    emp1: Uuid,
) -> TestResult {
    for payload in [
        json!({ "classroomId": Uuid::new_v4(), "employeeId": emp1, "semesterId": sem_active }),
        json!({ "classroomId": c1, "employeeId": emp1, "semesterId": Uuid::new_v4() }),
        json!({ "classroomId": c1, "employeeId": Uuid::new_v4(), "semesterId": sem_active }),
    ] {
        let (st, _) = app
            .bearer(
                Method::POST,
                "/classroom-supervisors",
                "admin",
                Some(payload),
            )
            .await?;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }

    app.employee_lookup.set_fail_503(true);
    let (st_503, _) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "admin",
            Some(json!({ "classroomId": c1, "employeeId": emp1, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    app.employee_lookup.set_fail_503(false);
    Ok(())
}

async fn assert_supervisor_create_conflict_and_multi_class(
    app: &TestApp,
    c1: Uuid,
    c2: Uuid,
    sem_active: Uuid,
    emp1: Uuid,
    emp2: Uuid,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (st1, body1) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "admin",
            Some(json!({ "classroomId": c1, "employeeId": emp1, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(body1["data"]["classroomId"], json!(c1));
    assert_eq!(body1["data"]["employeeId"], json!(emp1));
    assert_eq!(body1["data"]["semesterId"], json!(sem_active));
    assert_eq!(body1["data"]["classroom"]["code"], json!("VII-A"));
    assert_eq!(
        body1["data"]["semester"]["academicYear"]["name"],
        json!("2025/2026")
    );
    assert_eq!(
        body1["data"]["employee"]["user"]["profile"]["name"],
        json!("Ustadz Ali")
    );
    let sup1_id = data_uuid(&body1)?;

    let (st_dup, _) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "admin",
            Some(json!({ "classroomId": c1, "employeeId": emp2, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st2, body2) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "admin",
            Some(json!({ "classroomId": c2, "employeeId": emp1, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st2, StatusCode::CREATED);
    assert_eq!(body2["data"]["employeeId"], json!(emp1));
    let sup2_id = data_uuid(&body2)?;
    Ok((sup1_id, sup2_id))
}

async fn assert_supervisor_list(
    app: &TestApp,
    c1: Uuid,
    emp1: Uuid,
    sem_old: Uuid,
    sup1_id: Uuid,
) -> TestResult {
    let (st_def, body_def) = app
        .bearer(
            Method::GET,
            "/classroom-supervisors?limit=250",
            "read",
            None,
        )
        .await?;
    assert_eq!(st_def, StatusCode::OK);
    assert_eq!(body_def["meta"]["total"], json!(2));
    assert_eq!(body_def["meta"]["limit"], json!(100));

    let (st_flt, body_flt) = app
        .bearer(
            Method::GET,
            &format!("/classroom-supervisors?classroomId={c1}&employeeId={emp1}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_flt, StatusCode::OK);
    assert_eq!(body_flt["meta"]["total"], json!(1));
    assert_eq!(body_flt["data"][0]["id"], json!(sup1_id));

    let (st_old, body_old) = app
        .bearer(
            Method::GET,
            &format!("/classroom-supervisors?semesterId={sem_old}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_old, StatusCode::OK);
    assert_eq!(body_old["meta"]["total"], json!(1));
    Ok(())
}

async fn assert_supervisor_get_one(app: &TestApp, sup1_id: Uuid) -> TestResult {
    let (st_one, body_one) = app
        .bearer(
            Method::GET,
            &format!("/classroom-supervisors/{sup1_id}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_one, StatusCode::OK);
    assert_eq!(
        body_one["data"]["employee"]["user"]["profile"]["name"],
        json!("Ustadz Ali")
    );

    let (st_miss, _) = app
        .bearer(
            Method::GET,
            &format!("/classroom-supervisors/{}", Uuid::new_v4()),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_miss, StatusCode::NOT_FOUND);
    Ok(())
}

async fn assert_supervisor_patch_rejections(
    app: &TestApp,
    path1: &str,
    c2: Uuid,
    emp2: Uuid,
) -> TestResult {
    for (uri, payload, expected) in [
        (
            format!("/classroom-supervisors/{}", Uuid::new_v4()),
            json!({}),
            StatusCode::NOT_FOUND,
        ),
        (
            path1.to_owned(),
            json!({ "classroomId": Uuid::new_v4() }),
            StatusCode::NOT_FOUND,
        ),
        (
            path1.to_owned(),
            json!({ "semesterId": Uuid::new_v4() }),
            StatusCode::NOT_FOUND,
        ),
        (
            path1.to_owned(),
            json!({ "employeeId": Uuid::new_v4() }),
            StatusCode::NOT_FOUND,
        ),
        (
            path1.to_owned(),
            json!({ "classroomId": c2 }),
            StatusCode::CONFLICT,
        ),
    ] {
        let (st, _) = app
            .bearer(Method::PATCH, &uri, "admin", Some(payload))
            .await?;
        assert_eq!(st, expected);
    }

    app.employee_lookup.set_fail_503(true);
    let (st_503, _) = app
        .bearer(
            Method::PATCH,
            path1,
            "admin",
            Some(json!({ "employeeId": emp2 })),
        )
        .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    app.employee_lookup.set_fail_503(false);
    Ok(())
}

async fn assert_supervisor_patch_delete_and_recreate(
    app: &TestApp,
    c1: Uuid,
    sem_active: Uuid,
    emp1: Uuid,
    emp2: Uuid,
    sup1_id: Uuid,
) -> TestResult {
    let path1 = format!("/classroom-supervisors/{sup1_id}");
    let (st_upd, body_upd) = app
        .bearer(
            Method::PATCH,
            &path1,
            "admin",
            Some(json!({ "employeeId": emp2 })),
        )
        .await?;
    assert_eq!(st_upd, StatusCode::OK);
    assert_eq!(
        body_upd["data"]["employee"]["user"]["profile"]["name"],
        json!("Ustadzah Fatimah")
    );

    let (st_del, _) = app.bearer(Method::DELETE, &path1, "admin", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    let (st_del2, _) = app.bearer(Method::DELETE, &path1, "admin", None).await?;
    assert_eq!(st_del2, StatusCode::NOT_FOUND);
    let (st_gone, _) = app.bearer(Method::GET, &path1, "read", None).await?;
    assert_eq!(st_gone, StatusCode::NOT_FOUND);

    let (st_re, body_re) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "admin",
            Some(json!({ "classroomId": c1, "employeeId": emp1, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st_re, StatusCode::CREATED);
    assert_ne!(data_uuid(&body_re)?, sup1_id);
    Ok(())
}

async fn assert_supervisor_no_active_semester_order(
    app: &TestApp,
    pool: &PgPool,
    sem_active: Uuid,
) -> TestResult {
    sqlx::query("UPDATE semesters SET is_active = false WHERE id = $1")
        .bind(sem_active)
        .execute(pool)
        .await?;
    let (st_all, body_all) = app
        .bearer(Method::GET, "/classroom-supervisors", "read", None)
        .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(body_all["meta"]["total"], json!(3));
    assert_eq!(
        body_all["data"][0]["semester"]["academicYear"]["name"],
        json!("2025/2026")
    );
    assert_eq!(
        body_all["data"][2]["semester"]["academicYear"]["name"],
        json!("2024/2025")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classroom_supervisors_crud_employee_exists_and_soft_delete_recreate(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_classroom_perms(&app).await;
    let y_active = insert_year(&pool, "2025/2026", 2025, true).await?;
    let y_old = insert_year(&pool, "2024/2025", 2024, false).await?;
    let grade_7 = insert_grade(&pool, 7, "VII").await?;
    let sem_active = insert_semester(&pool, y_active, "Ganjil", 1, true).await?;
    let sem_old = insert_semester(&pool, y_old, "Genap", 2, false).await?;
    let c1 = insert_classroom(&pool, y_active, grade_7, "VII-A", Some("Al-Farabi")).await?;
    let c2 = insert_classroom(&pool, y_active, grade_7, "VII-B", None).await?;
    let c_old = insert_classroom(&pool, y_old, grade_7, "VII-A", None).await?;
    let (emp1, _) = seed_employee(&app, "198101", "guru.ali", "Ustadz Ali").await;
    let (emp2, _) = seed_employee(&app, "198102", "guru.fatimah", "Ustadzah Fatimah").await;

    assert_supervisor_auth(&app, c1, sem_active, emp1).await?;
    assert_supervisor_employee_and_fk_guards(&app, c1, sem_active, emp1).await?;
    let (sup1_id, _) =
        assert_supervisor_create_conflict_and_multi_class(&app, c1, c2, sem_active, emp1, emp2)
            .await?;
    let (st_old, _) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "admin",
            Some(json!({ "classroomId": c_old, "employeeId": emp2, "semesterId": sem_old })),
        )
        .await?;
    assert_eq!(st_old, StatusCode::CREATED);

    assert_supervisor_list(&app, c1, emp1, sem_old, sup1_id).await?;
    assert_supervisor_get_one(&app, sup1_id).await?;
    assert_supervisor_patch_rejections(
        &app,
        &format!("/classroom-supervisors/{sup1_id}"),
        c2,
        emp2,
    )
    .await?;
    assert_supervisor_patch_delete_and_recreate(&app, c1, sem_active, emp1, emp2, sup1_id).await?;
    assert_supervisor_no_active_semester_order(&app, &pool, sem_active).await
}

async fn assert_structure_auth_and_method_not_allowed(app: &TestApp) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/classroom-structures",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_forbid, _) = app
        .bearer(Method::GET, "/classroom-structures", "none", None)
        .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);
    let (st_no_get_id, _) = app
        .bearer(
            Method::GET,
            &format!("/classroom-structures/{}", Uuid::new_v4()),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_no_get_id, StatusCode::METHOD_NOT_ALLOWED);
    Ok(())
}

async fn assert_structure_create_rejections(
    app: &TestApp,
    c1: Uuid,
    sem_active: Uuid,
    s1: Uuid,
) -> TestResult {
    let (st_dup_officer, _) = app
        .bearer(
            Method::POST,
            "/classroom-structures",
            "admin",
            Some(json!({
                "classroomId": c1,
                "semesterId": sem_active,
                "presidentId": s1,
                "vicePresidentId": s1
            })),
        )
        .await?;
    assert_eq!(st_dup_officer, StatusCode::BAD_REQUEST);

    for payload in [
        json!({ "classroomId": Uuid::new_v4(), "semesterId": sem_active }),
        json!({ "classroomId": c1, "semesterId": Uuid::new_v4() }),
    ] {
        let (st, _) = app
            .bearer(
                Method::POST,
                "/classroom-structures",
                "admin",
                Some(payload),
            )
            .await?;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }
    Ok(())
}

async fn assert_structure_create_enriched(
    app: &TestApp,
    c1: Uuid,
    sem_active: Uuid,
    officers: [Uuid; 4],
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let [s1, s2, s3, s4] = officers;
    let (st_ok, body_ok) = app
        .bearer(
            Method::POST,
            "/classroom-structures",
            "admin",
            Some(json!({
                "classroomId": c1,
                "semesterId": sem_active,
                "presidentId": s1,
                "vicePresidentId": s2,
                "secretaryId": s3,
                "treasurerId": s4
            })),
        )
        .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(
        body_ok["data"]["president"]["user"]["profile"]["name"],
        json!("Ahmad Ketua")
    );
    assert_eq!(
        body_ok["data"]["vicePresident"]["user"]["profile"]["name"],
        json!("Budi Wakil")
    );
    assert_eq!(
        body_ok["data"]["secretary"]["user"]["profile"]["name"],
        json!("Citra Sekretaris")
    );
    assert_eq!(
        body_ok["data"]["treasurer"]["user"]["profile"]["name"],
        json!("Dina Bendahara")
    );
    data_uuid(&body_ok)
}

async fn assert_structure_duplicate_unseeded_and_list(
    app: &TestApp,
    c1: Uuid,
    c2: Uuid,
    sem_active: Uuid,
    st1_id: Uuid,
) -> TestResult {
    let (st_dup, _) = app
        .bearer(
            Method::POST,
            "/classroom-structures",
            "admin",
            Some(json!({ "classroomId": c1, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let unknown_stu = Uuid::new_v4();
    let (st_unseeded, body_unseeded) = app
        .bearer(
            Method::POST,
            "/classroom-structures",
            "admin",
            Some(json!({
                "classroomId": c2,
                "semesterId": sem_active,
                "presidentId": unknown_stu
            })),
        )
        .await?;
    assert_eq!(st_unseeded, StatusCode::CREATED);
    assert_eq!(body_unseeded["data"]["presidentId"], json!(unknown_stu));
    assert!(body_unseeded["data"]["president"].is_null());

    let (st_list, body_list) = app
        .bearer(
            Method::GET,
            &format!("/classroom-structures?classroomId={c1}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(body_list["meta"]["total"], json!(1));
    assert_eq!(body_list["data"][0]["id"], json!(st1_id));
    Ok(())
}

async fn assert_structure_patch_swaps(
    app: &TestApp,
    path: &str,
    officers: [Uuid; 4],
) -> TestResult {
    let [s1, _s2, s3, s4] = officers;
    let (st_dup, _) = app
        .bearer(
            Method::PATCH,
            path,
            "admin",
            Some(json!({ "vicePresidentId": s1 })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::BAD_REQUEST);

    let (st_swap, body_swap) = app
        .bearer(
            Method::PATCH,
            path,
            "admin",
            Some(json!({ "presidentId": null, "vicePresidentId": s1 })),
        )
        .await?;
    assert_eq!(st_swap, StatusCode::OK);
    assert!(body_swap["data"]["presidentId"].is_null());
    assert!(body_swap["data"]["president"].is_null());
    assert_eq!(body_swap["data"]["vicePresidentId"], json!(s1));
    assert_eq!(
        body_swap["data"]["vicePresident"]["user"]["profile"]["name"],
        json!("Ahmad Ketua")
    );
    assert_eq!(body_swap["data"]["secretaryId"], json!(s3));
    assert_eq!(body_swap["data"]["treasurerId"], json!(s4));

    let (st_pair_swap, body_pair) = app
        .bearer(
            Method::PATCH,
            path,
            "admin",
            Some(json!({ "secretaryId": s4, "treasurerId": s3 })),
        )
        .await?;
    assert_eq!(st_pair_swap, StatusCode::OK);
    assert_eq!(body_pair["data"]["secretaryId"], json!(s4));
    assert_eq!(body_pair["data"]["treasurerId"], json!(s3));
    Ok(())
}

async fn assert_structure_patch_errors_delete_recreate(
    app: &TestApp,
    c1: Uuid,
    c2: Uuid,
    sem_active: Uuid,
    st1_id: Uuid,
) -> TestResult {
    let path = format!("/classroom-structures/{st1_id}");
    for (uri, body, expected) in [
        (
            format!("/classroom-structures/{}", Uuid::new_v4()),
            json!({}),
            StatusCode::NOT_FOUND,
        ),
        (
            path.clone(),
            json!({ "classroomId": Uuid::new_v4() }),
            StatusCode::NOT_FOUND,
        ),
        (
            path.clone(),
            json!({ "semesterId": Uuid::new_v4() }),
            StatusCode::NOT_FOUND,
        ),
        (
            path.clone(),
            json!({ "classroomId": c2 }),
            StatusCode::CONFLICT,
        ),
    ] {
        let (st, _) = app.bearer(Method::PATCH, &uri, "admin", Some(body)).await?;
        assert_eq!(st, expected);
    }

    let (st_del, _) = app.bearer(Method::DELETE, &path, "admin", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    let (st_del2, _) = app.bearer(Method::DELETE, &path, "admin", None).await?;
    assert_eq!(st_del2, StatusCode::NOT_FOUND);

    let calls_before = app.student_lookup.call_count();
    let (st_re, body_re) = app
        .bearer(
            Method::POST,
            "/classroom-structures",
            "admin",
            Some(json!({ "classroomId": c1, "semesterId": sem_active })),
        )
        .await?;
    assert_eq!(st_re, StatusCode::CREATED);
    assert_ne!(data_uuid(&body_re)?, st1_id);
    assert_eq!(app.student_lookup.call_count(), calls_before);
    Ok(())
}

async fn assert_structure_no_active_semester_and_soft_deleted_joins(
    app: &TestApp,
    pool: &PgPool,
    c1: Uuid,
    c2: Uuid,
    sem_active: Uuid,
) -> TestResult {
    sqlx::query("UPDATE semesters SET is_active = false WHERE id = $1")
        .bind(sem_active)
        .execute(pool)
        .await?;
    let (st_all, body_all) = app
        .bearer(Method::GET, "/classroom-structures?limit=500", "read", None)
        .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(body_all["meta"]["total"], json!(2));
    assert_eq!(body_all["meta"]["limit"], json!(100));
    let mut expected_order = [c1, c2];
    expected_order.sort();
    assert_eq!(body_all["data"][0]["classroomId"], json!(expected_order[0]));
    assert_eq!(body_all["data"][1]["classroomId"], json!(expected_order[1]));

    sqlx::query("UPDATE classrooms SET deleted_at = now() WHERE id = $1")
        .bind(c2)
        .execute(pool)
        .await?;
    let (st_after, body_after) = app
        .bearer(Method::GET, "/classroom-structures", "read", None)
        .await?;
    assert_eq!(st_after, StatusCode::OK);
    assert_eq!(body_after["meta"]["total"], json!(1));
    assert_eq!(body_after["data"][0]["classroomId"], json!(c1));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classroom_structures_crud_patch_swap_and_student_enrichment(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_classroom_perms(&app).await;
    let y_active = insert_year(&pool, "2025/2026", 2025, true).await?;
    let grade_7 = insert_grade(&pool, 7, "VII").await?;
    let sem_active = insert_semester(&pool, y_active, "Ganjil", 1, true).await?;
    let c1 = insert_classroom(&pool, y_active, grade_7, "VII-A", Some("Ibnu Sina")).await?;
    let c2 = insert_classroom(&pool, y_active, grade_7, "VII-B", None).await?;

    let (s1, _) = seed_student(&app, "25001", "stu.1", "Ahmad Ketua").await;
    let (s2, _) = seed_student(&app, "25002", "stu.2", "Budi Wakil").await;
    let (s3, _) = seed_student(&app, "25003", "stu.3", "Citra Sekretaris").await;
    let (s4, _) = seed_student(&app, "25004", "stu.4", "Dina Bendahara").await;
    let officers = [s1, s2, s3, s4];

    assert_structure_auth_and_method_not_allowed(&app).await?;
    assert_structure_create_rejections(&app, c1, sem_active, s1).await?;
    let st1_id = assert_structure_create_enriched(&app, c1, sem_active, officers).await?;
    assert_structure_duplicate_unseeded_and_list(&app, c1, c2, sem_active, st1_id).await?;
    assert_structure_patch_swaps(&app, &format!("/classroom-structures/{st1_id}"), officers)
        .await?;
    assert_structure_patch_errors_delete_recreate(&app, c1, c2, sem_active, st1_id).await?;
    assert_structure_no_active_semester_and_soft_deleted_joins(&app, &pool, c1, c2, sem_active)
        .await
}

#[sqlx::test(migrations = "./migrations")]
async fn classroom_context_internal_returns_populated_supervisor_and_structure(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_classroom_perms(&app).await;
    let year = insert_year(&pool, "2025/2026", 2025, true).await?;
    let grade_7 = insert_grade(&pool, 7, "VII").await?;
    let sem = insert_semester(&pool, year, "Ganjil", 1, true).await?;
    let classroom_id = insert_classroom(&pool, year, grade_7, "VII-A", Some("Al-Kindi")).await?;

    let (emp_id, _) = seed_employee(&app, "199010", "guru.ctx", "Ustadz Context").await;
    let (pres_id, _) = seed_student(&app, "25101", "stu.pres", "Santri Ketua").await;
    let (sec_id, _) = seed_student(&app, "25102", "stu.sec", "Santri Sekretaris").await;

    let (st_sup, sup_body) = app
        .bearer(
            Method::POST,
            "/classroom-supervisors",
            "admin",
            Some(json!({
                "classroomId": classroom_id,
                "employeeId": emp_id,
                "semesterId": sem
            })),
        )
        .await?;
    assert_eq!(st_sup, StatusCode::CREATED);

    let (st_str, str_body) = app
        .bearer(
            Method::POST,
            "/classroom-structures",
            "admin",
            Some(json!({
                "classroomId": classroom_id,
                "semesterId": sem,
                "presidentId": pres_id,
                "secretaryId": sec_id
            })),
        )
        .await?;
    assert_eq!(st_str, StatusCode::CREATED);

    let (st_ctx, ctx_body) = app
        .internal(
            Method::GET,
            &format!("/classrooms/{classroom_id}/context?semesterId={sem}"),
            None,
        )
        .await?;
    assert_eq!(st_ctx, StatusCode::OK);
    assert_eq!(ctx_body["data"]["supervisor"], sup_body["data"]);
    assert_eq!(ctx_body["data"]["structure"], str_body["data"]);
    Ok(())
}

#[test]
fn openapi_registers_classroom_supervisors_and_structures_operations() {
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
    assert_eq!(count_for("/classroom-supervisors"), 5);
    assert_eq!(count_for("/classroom-structures"), 4);
    assert_eq!(count_for("/classrooms"), 17);
    let structure_item = doc.paths.paths.get("/classroom-structures/{id}");
    assert!(structure_item.is_some());
    assert!(structure_item.is_some_and(|item| item.get.is_none()));
}
