mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use academic_service::platform::employee_lookup::EmployeeRef;
use academic_service::platform::profile_lookup::ProfileSummary;
use platform_core::identity::Identity;

struct InternalFixture {
    y1: Uuid,
    sem1a: Uuid,
    c1: Uuid,
    subj1: Uuid,
    ta1: Uuid,
    ta_orphan: Uuid,
    ta_deleted: Uuid,
    emp1: Uuid,
    emp1_user: Uuid,
    emp2: Uuid,
    emp_orphan: Uuid,
}

async fn grant_perms(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity
        .grant("read", &["teaching-assignments.read"])
        .await;
    app.identity
        .grant("read_own_only", &["teaching-assignments.read-own"])
        .await;
    app.identity
        .grant(
            "admin",
            &[
                "teaching-assignments.read",
                "teaching-assignments.create",
                "teaching-assignments.update",
                "teaching-assignments.delete",
            ],
        )
        .await;
}

async fn grant_user_token(app: &TestApp, token: &str, user_id: Uuid, perms: &[&str]) {
    app.identity
        .insert(
            token,
            Identity {
                user_id: user_id.to_string(),
                username: format!("user-{token}"),
                session_id: format!("sess-{token}"),
                roles: Vec::new(),
                permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
            },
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

async fn insert_subject(
    pool: &PgPool,
    code: Option<&str>,
    name: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO subjects (code, name) VALUES ($1, $2) RETURNING id")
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

fn parse_uuid(val: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = val.as_str().ok_or("expected uuid string")?;
    Ok(Uuid::parse_str(raw)?)
}

async fn assert_create_auth_and_validation(
    app: &TestApp,
    emp1: Uuid,
    subj1: Uuid,
    sem_active: Uuid,
    c1: Uuid,
    c_other_year: Uuid,
) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/teaching-assignments",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_forbid, _) = app
        .bearer(Method::GET, "/teaching-assignments", "none", None)
        .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);
    let (st_no_create, _) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "read",
            Some(json!({
                "employeeId": emp1,
                "classroomIds": [c1],
                "subjectId": subj1,
                "semesterId": sem_active
            })),
        )
        .await?;
    assert_eq!(st_no_create, StatusCode::FORBIDDEN);

    let too_many: Vec<Uuid> = (0..101).map(|_| Uuid::new_v4()).collect();
    for payload in [
        json!({ "employeeId": emp1, "classroomIds": [], "subjectId": subj1, "semesterId": sem_active }),
        json!({ "employeeId": emp1, "classroomIds": too_many, "subjectId": subj1, "semesterId": sem_active }),
        json!({ "employeeId": emp1, "classroomIds": [c1], "subjectId": subj1, "semesterId": Uuid::new_v4() }),
        json!({ "employeeId": emp1, "classroomIds": [c1], "subjectId": Uuid::new_v4(), "semesterId": sem_active }),
        json!({ "employeeId": emp1, "classroomIds": [Uuid::new_v4()], "subjectId": subj1, "semesterId": sem_active }),
        json!({ "employeeId": emp1, "classroomIds": [c1, c_other_year], "subjectId": subj1, "semesterId": sem_active }),
    ] {
        let (st, _) = app
            .bearer(
                Method::POST,
                "/teaching-assignments",
                "admin",
                Some(payload),
            )
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

fn assert_dto_ids_and_employee(
    item: &Value,
    emp1: Uuid,
    emp1_user: Uuid,
    subj1: Uuid,
    c1: Uuid,
    sem_active: Uuid,
) {
    assert_eq!(
        (
            &item["employeeId"],
            &item["subjectId"],
            &item["classroomId"],
            &item["semesterId"]
        ),
        (&json!(emp1), &json!(subj1), &json!(c1), &json!(sem_active))
    );
    assert_eq!(item["passingScore"], Value::Null);
    assert_eq!(
        (&item["employee"]["id"], &item["employee"]["userId"]),
        (&json!(emp1), &json!(emp1_user))
    );
    assert!(item["employee"].get("nip").is_none());
    assert_eq!(
        item["employee"]["user"]["profile"]["name"],
        json!("Ustadz Ali")
    );
}

fn assert_dto_relations(item: &Value) {
    assert_eq!(
        (&item["subject"]["code"], &item["subject"]["name"]),
        (&json!("MTK"), &json!("Matematika"))
    );
    assert_eq!(
        (
            &item["classroom"]["code"],
            &item["classroom"]["name"],
            &item["classroom"]["grade"]["level"],
            &item["classroom"]["grade"]["name"],
        ),
        (
            &json!("VII-A"),
            &json!("7A"),
            &json!(7),
            &json!("Kelas VII")
        )
    );
    assert_eq!(
        (
            &item["semester"]["startDate"],
            &item["semester"]["academicYear"]["name"],
        ),
        (&json!("2025-07-14"), &json!("2025/2026"))
    );
}

async fn assert_list_ordering_and_filters(
    app: &TestApp,
    c1: Uuid,
    c2: Uuid,
    c3: Uuid,
    sem_y2: Uuid,
    ta1: Uuid,
) -> TestResult {
    let (st_one, body_one) = app
        .bearer(
            Method::GET,
            &format!("/teaching-assignments/{ta1}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_one, StatusCode::OK);
    assert_eq!(body_one["data"]["id"], json!(ta1));

    let (st_list, body_list) = app
        .bearer(Method::GET, "/teaching-assignments?limit=500", "read", None)
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(
        (&body_list["meta"]["total"], &body_list["meta"]["limit"]),
        (&json!(3), &json!(100))
    );
    let ids: Vec<Uuid> = body_list["data"]
        .as_array()
        .ok_or("missing data array")?
        .iter()
        .map(|row| parse_uuid(&row["classroomId"]))
        .collect::<Result<_, _>>()?;
    assert_eq!(ids, vec![c1, c2, c3]);

    let (st_other, body_other) = app
        .bearer(
            Method::GET,
            &format!("/teaching-assignments?semesterId={sem_y2}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_other, StatusCode::OK);
    assert_eq!(body_other["meta"]["total"], json!(1));
    Ok(())
}

async fn create_set_score_and_delete(
    app: &TestApp,
    emp1: Uuid,
    c2: Uuid,
    subj1: Uuid,
    sem_active: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let payload = json!({
        "employeeId": emp1, "classroomIds": [c2],
        "subjectId": subj1, "semesterId": sem_active
    });
    let (st_c2, body_c2) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "admin",
            Some(payload),
        )
        .await?;
    assert_eq!(st_c2, StatusCode::CREATED);
    let ta_c2_id = parse_uuid(&body_c2["data"]["created"][0]["id"])?;
    let uri = format!("/teaching-assignments/{ta_c2_id}");
    let (st_ps, _) = app
        .bearer(
            Method::PATCH,
            &uri,
            "admin",
            Some(json!({ "passingScore": 85 })),
        )
        .await?;
    assert_eq!(st_ps, StatusCode::OK);
    let (st_del, _) = app.bearer(Method::DELETE, &uri, "admin", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    let (st_del_again, _) = app.bearer(Method::DELETE, &uri, "admin", None).await?;
    assert_eq!(st_del_again, StatusCode::NOT_FOUND);
    let (st_gone, _) = app.bearer(Method::GET, &uri, "read", None).await?;
    assert_eq!(st_gone, StatusCode::NOT_FOUND);
    Ok(ta_c2_id)
}

#[sqlx::test(migrations = "./migrations")]
async fn teaching_assignments_multi_create_restore_resets_passing_score_and_all_skipped_409(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_perms(&app).await;
    let y1 = insert_year(&pool, "2025/2026", 2025, true).await?;
    let y2 = insert_year(&pool, "2024/2025", 2024, false).await?;
    let g7 = insert_grade(&pool, 7, "Kelas VII").await?;
    let sem_active = insert_semester(&pool, y1, "Ganjil", 1, true).await?;
    let sem_y2 = insert_semester(&pool, y2, "Ganjil Lama", 1, false).await?;
    let c1 = insert_classroom(&pool, y1, g7, "VII-A", Some("7A")).await?;
    let c2 = insert_classroom(&pool, y1, g7, "VII-B", Some("7B")).await?;
    let c3 = insert_classroom(&pool, y1, g7, "VII-C", None).await?;
    let c_y2 = insert_classroom(&pool, y2, g7, "OLD-A", Some("Old A")).await?;
    let subj1 = insert_subject(&pool, Some("MTK"), "Matematika").await?;
    let (emp1, emp1_user) = seed_employee(&app, "198101", "guru.ali", "Ustadz Ali").await;

    assert_create_auth_and_validation(&app, emp1, subj1, sem_active, c1, c_y2).await?;

    let (st_first, body_first) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "admin",
            Some(json!({
                "employeeId": emp1,
                "classroomIds": [c1, c1],
                "subjectId": subj1,
                "semesterId": sem_active
            })),
        )
        .await?;
    assert_eq!(st_first, StatusCode::CREATED);
    let ta1 = parse_uuid(&body_first["data"]["created"][0]["id"])?;
    assert_dto_ids_and_employee(
        &body_first["data"]["created"][0],
        emp1,
        emp1_user,
        subj1,
        c1,
        sem_active,
    );
    assert_dto_relations(&body_first["data"]["created"][0]);

    let ta_c2_id = create_set_score_and_delete(&app, emp1, c2, subj1, sem_active).await?;

    let (st_multi, body_multi) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "admin",
            Some(json!({
                "employeeId": emp1,
                "classroomIds": [c1, c2, c3],
                "subjectId": subj1,
                "semesterId": sem_active
            })),
        )
        .await?;
    assert_eq!(st_multi, StatusCode::CREATED);
    assert_eq!(
        (
            &body_multi["data"]["created"][0]["id"],
            &body_multi["data"]["created"][0]["passingScore"],
            &body_multi["data"]["created"][1]["classroomId"],
            &body_multi["data"]["skipped"],
        ),
        (
            &json!(ta_c2_id),
            &Value::Null,
            &json!(c3),
            &json!([{ "classroomId": c1, "reason": "ALREADY_ASSIGNED" }]),
        )
    );

    let (st_all_skip, _) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "admin",
            Some(json!({
                "employeeId": emp1,
                "classroomIds": [c1, c2],
                "subjectId": subj1,
                "semesterId": sem_active
            })),
        )
        .await?;
    assert_eq!(st_all_skip, StatusCode::CONFLICT);

    let (st_y2, _) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "admin",
            Some(json!({
                "employeeId": emp1,
                "classroomIds": [c_y2],
                "subjectId": subj1,
                "semesterId": sem_y2
            })),
        )
        .await?;
    assert_eq!(st_y2, StatusCode::CREATED);
    assert_list_ordering_and_filters(&app, c1, c2, c3, sem_y2, ta1).await?;

    sqlx::query("UPDATE semesters SET is_active = false")
        .execute(&pool)
        .await?;
    let (st_no_active, body_no_active) = app
        .bearer(Method::GET, "/teaching-assignments", "read", None)
        .await?;
    assert_eq!(st_no_active, StatusCode::OK);
    assert_eq!(body_no_active["meta"]["total"], json!(4));
    Ok(())
}

async fn assert_patch_passing_score_lifecycle(app: &TestApp, ta1: Uuid) -> TestResult {
    let (st_404, _) = app
        .bearer(
            Method::PATCH,
            &format!("/teaching-assignments/{}", Uuid::new_v4()),
            "admin",
            Some(json!({ "passingScore": 80 })),
        )
        .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);

    for (payload, expected) in [
        (json!({ "passingScore": 80 }), json!(80)),
        (json!({}), json!(80)),
        (json!({ "passingScore": null }), Value::Null),
        (json!({ "passingScore": 0 }), json!(0)),
        (json!({ "passingScore": 100 }), json!(100)),
        (json!({ "passingScore": null }), Value::Null),
    ] {
        let (st, body) = app
            .bearer(
                Method::PATCH,
                &format!("/teaching-assignments/{ta1}"),
                "admin",
                Some(payload),
            )
            .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["data"]["passingScore"], expected);
    }
    Ok(())
}

async fn assert_patch_validation_and_conflict(
    app: &TestApp,
    ta1: Uuid,
    c2: Uuid,
    c_y2: Uuid,
    sem_y2: Uuid,
    emp2: Uuid,
) -> TestResult {
    for bad_payload in [
        json!({ "passingScore": -1 }),
        json!({ "passingScore": 101 }),
        json!({ "classroomId": c_y2 }),
        json!({ "semesterId": sem_y2 }),
        json!({ "classroomId": Uuid::new_v4() }),
        json!({ "semesterId": Uuid::new_v4() }),
        json!({ "subjectId": Uuid::new_v4() }),
    ] {
        let (st, _) = app
            .bearer(
                Method::PATCH,
                &format!("/teaching-assignments/{ta1}"),
                "admin",
                Some(bad_payload),
            )
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (st_dup, _) = app
        .bearer(
            Method::PATCH,
            &format!("/teaching-assignments/{ta1}"),
            "admin",
            Some(json!({ "classroomId": c2, "employeeId": emp2 })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    Ok(())
}

async fn assert_me_permissions_and_unmapped_user(app: &TestApp) -> TestResult {
    let (st_forbid_read, _) = app
        .bearer(Method::GET, "/teaching-assignments/me", "read", None)
        .await?;
    assert_eq!(st_forbid_read, StatusCode::FORBIDDEN);
    let (st_forbid_list, _) = app
        .bearer(Method::GET, "/teaching-assignments", "read_own_only", None)
        .await?;
    assert_eq!(st_forbid_list, StatusCode::FORBIDDEN);

    let employee_before = app.employee_lookup.call_count();
    let prof_before = app.profile_lookup.call_count();
    let (st_empty, body_empty) = app
        .bearer(
            Method::GET,
            "/teaching-assignments/me",
            "read_own_only",
            None,
        )
        .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(
        (&body_empty["data"], &body_empty["meta"]["total"]),
        (&json!([]), &json!(0))
    );
    assert_eq!(
        (
            app.employee_lookup.call_count(),
            app.profile_lookup.call_count()
        ),
        (employee_before + 1, prof_before)
    );
    Ok(())
}

async fn assert_me_mapped_user_and_fail_closed(
    app: &TestApp,
    emp1: Uuid,
    emp1_user: Uuid,
    emp2: Uuid,
) -> TestResult {
    grant_user_token(
        app,
        "emp1_me",
        emp1_user,
        &["teaching-assignments.read-own"],
    )
    .await;
    let (st_mine, body_mine) = app
        .bearer(
            Method::GET,
            &format!("/teaching-assignments/me?employeeId={emp2}"),
            "emp1_me",
            None,
        )
        .await?;
    assert_eq!(st_mine, StatusCode::OK);
    assert_eq!(
        (
            &body_mine["meta"]["total"],
            &body_mine["data"][0]["employeeId"],
        ),
        (&json!(1), &json!(emp1))
    );

    app.employee_lookup.set_fail_503(true);
    let (st_503, _) = app
        .bearer(Method::GET, "/teaching-assignments/me", "emp1_me", None)
        .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    app.employee_lookup.set_fail_503(false);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn teaching_assignments_patch_passing_score_and_me_self_service(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_perms(&app).await;
    let y1 = insert_year(&pool, "2025/2026", 2025, true).await?;
    let y2 = insert_year(&pool, "2024/2025", 2024, false).await?;
    let g7 = insert_grade(&pool, 7, "Kelas VII").await?;
    let sem1 = insert_semester(&pool, y1, "Ganjil", 1, true).await?;
    let sem2 = insert_semester(&pool, y2, "Ganjil Lama", 1, false).await?;
    let c1 = insert_classroom(&pool, y1, g7, "VII-A", Some("7A")).await?;
    let c2 = insert_classroom(&pool, y1, g7, "VII-B", Some("7B")).await?;
    let c_y2 = insert_classroom(&pool, y2, g7, "OLD-A", Some("Old A")).await?;
    let subj1 = insert_subject(&pool, Some("MTK"), "Matematika").await?;
    let (emp1, emp1_user) = seed_employee(&app, "198101", "guru.ali", "Ustadz Ali").await;
    let (emp2, _) = seed_employee(&app, "198102", "guru.budi", "Ustadz Budi").await;

    let (_, b1) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "admin",
            Some(json!({
                "employeeId": emp1,
                "classroomIds": [c1],
                "subjectId": subj1,
                "semesterId": sem1
            })),
        )
        .await?;
    let ta1 = parse_uuid(&b1["data"]["created"][0]["id"])?;
    let (st_b2, _) = app
        .bearer(
            Method::POST,
            "/teaching-assignments",
            "admin",
            Some(json!({
                "employeeId": emp2,
                "classroomIds": [c2],
                "subjectId": subj1,
                "semesterId": sem1
            })),
        )
        .await?;
    assert_eq!(st_b2, StatusCode::CREATED);

    assert_patch_passing_score_lifecycle(&app, ta1).await?;
    assert_patch_validation_and_conflict(&app, ta1, c2, c_y2, sem2, emp2).await?;
    assert_me_permissions_and_unmapped_user(&app).await?;
    assert_me_mapped_user_and_fail_closed(&app, emp1, emp1_user, emp2).await?;
    Ok(())
}

async fn assert_internal_by_ids_guards(app: &TestApp) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::POST,
        "/teaching-assignments/by-ids",
        None,
        None,
        Some(json!({ "ids": [] })),
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    let employee_0 = app.employee_lookup.call_count();
    let prof_0 = app.profile_lookup.call_count();
    let (st_empty, body_empty) = app
        .internal(
            Method::POST,
            "/teaching-assignments/by-ids",
            Some(json!({ "ids": [] })),
        )
        .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(body_empty["data"], json!([]));
    assert_eq!(
        (
            app.employee_lookup.call_count(),
            app.profile_lookup.call_count()
        ),
        (employee_0, prof_0)
    );

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (st_over, _) = app
        .internal(
            Method::POST,
            "/teaching-assignments/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn assert_internal_by_ids_payload(app: &TestApp, fx: &InternalFixture) -> TestResult {
    let (st_ids, body_ids) = app
        .internal(
            Method::POST,
            "/teaching-assignments/by-ids",
            Some(json!({ "ids": [fx.ta1, fx.ta_orphan, fx.ta_deleted, Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(st_ids, StatusCode::OK);
    let arr = body_ids["data"].as_array().ok_or("missing array")?;
    assert_eq!(arr.len(), 2);
    assert_eq!(
        (
            &arr[0]["id"],
            &arr[0]["employeeId"],
            &arr[0]["employeeUserId"],
            &arr[0]["subjectCode"],
            &arr[0]["subjectName"],
            &arr[0]["classroomCode"],
            &arr[0]["classroomName"],
            &arr[0]["passingScore"],
        ),
        (
            &json!(fx.ta1),
            &json!(fx.emp1),
            &json!(fx.emp1_user),
            &json!("MTK"),
            &json!("Matematika"),
            &json!("VII-A"),
            &json!("7A"),
            &json!(78),
        )
    );
    assert_eq!(
        (&arr[1]["id"], &arr[1]["employeeUserId"]),
        (&json!(fx.ta_orphan), &Value::Null)
    );
    Ok(())
}

async fn assert_internal_by_ids_and_by_employee(app: &TestApp, fx: &InternalFixture) -> TestResult {
    let prof_0 = app.profile_lookup.call_count();
    app.profile_lookup.set_fail_503(true);
    assert_internal_by_ids_payload(app, fx).await?;

    let (st_by_emp, body_by_emp) = app
        .internal(
            Method::GET,
            &format!(
                "/teaching-assignments/by-employee?employeeId={}&semesterId={}",
                fx.emp1, fx.sem1a
            ),
            None,
        )
        .await?;
    assert_eq!(st_by_emp, StatusCode::OK);
    let emp_rows = body_by_emp["data"].as_array().ok_or("missing array")?;
    assert_eq!(emp_rows.len(), 3);
    assert_eq!(emp_rows[0]["employeeUserId"], json!(fx.emp1_user));

    let employee_before_empty = app.employee_lookup.call_count();
    let (st_emp_none, body_emp_none) = app
        .internal(
            Method::GET,
            &format!(
                "/teaching-assignments/by-employee?employeeId={}&semesterId={}",
                Uuid::new_v4(),
                fx.sem1a
            ),
            None,
        )
        .await?;
    assert_eq!(st_emp_none, StatusCode::OK);
    assert_eq!(body_emp_none["data"], json!([]));
    assert_eq!(
        (
            app.employee_lookup.call_count(),
            app.profile_lookup.call_count()
        ),
        (employee_before_empty, prof_0)
    );
    app.profile_lookup.set_fail_503(false);
    Ok(())
}

async fn assert_internal_employee_ids_and_load(app: &TestApp, fx: &InternalFixture) -> TestResult {
    let mut expected_emps = vec![fx.emp1, fx.emp2, fx.emp_orphan];
    expected_emps.sort();
    let (st_emps, body_emps) = app
        .internal(
            Method::GET,
            &format!(
                "/teaching-assignments/employee-ids?academicYearId={}",
                fx.y1
            ),
            None,
        )
        .await?;
    assert_eq!(st_emps, StatusCode::OK);
    assert_eq!(body_emps["data"], json!(expected_emps));

    let (st_load, body_load) = app
        .internal(
            Method::GET,
            &format!(
                "/teaching-assignments/load?employeeId={}&semesterId={}",
                fx.emp1, fx.sem1a
            ),
            None,
        )
        .await?;
    assert_eq!(st_load, StatusCode::OK);
    assert_eq!(
        body_load["data"],
        json!({ "classroomCount": 2, "subjectCount": 2 })
    );
    Ok(())
}

async fn assert_internal_find(app: &TestApp, fx: &InternalFixture) -> TestResult {
    let (st_find, body_find) = app
        .internal(
            Method::GET,
            &format!(
                "/teaching-assignments/find?classroomId={}&subjectId={}&semesterId={}",
                fx.c1, fx.subj1, fx.sem1a
            ),
            None,
        )
        .await?;
    assert_eq!(st_find, StatusCode::OK);
    assert_eq!(body_find["data"], json!({ "id": fx.ta1 }));

    let (st_find_none, body_find_none) = app
        .internal(
            Method::GET,
            &format!(
                "/teaching-assignments/find?classroomId={}&subjectId={}&semesterId={}",
                Uuid::new_v4(),
                fx.subj1,
                fx.sem1a
            ),
            None,
        )
        .await?;
    assert_eq!(st_find_none, StatusCode::OK);
    assert_eq!(body_find_none["data"], Value::Null);
    Ok(())
}

async fn assert_internal_exists_and_bad_uuids(app: &TestApp, fx: &InternalFixture) -> TestResult {
    for (uri, expected) in [
        (
            format!(
                "/teaching-assignments/{}/exists?employeeId={}",
                fx.ta1, fx.emp1
            ),
            true,
        ),
        (
            format!(
                "/teaching-assignments/{}/exists?employeeId={}",
                fx.ta1, fx.emp2
            ),
            false,
        ),
        (format!("/teaching-assignments/{}/exists", fx.ta1), true),
        (
            format!("/teaching-assignments/{}/exists", fx.ta_deleted),
            false,
        ),
    ] {
        let (st, body) = app.internal(Method::GET, &uri, None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["data"], json!({ "exists": expected }));
    }

    for bad_uri in [
        "/teaching-assignments/find?classroomId=not-a-uuid&subjectId=bad&semesterId=bad".to_owned(),
        format!(
            "/teaching-assignments/{}/exists?employeeId=not-a-uuid",
            fx.ta1
        ),
        "/teaching-assignments/not-a-uuid/exists".to_owned(),
        "/teaching-assignments/employee-ids?academicYearId=not-a-uuid".to_owned(),
        "/teaching-assignments/load?employeeId=not-a-uuid&semesterId=bad".to_owned(),
    ] {
        let (st_bad, _) = app.internal(Method::GET, &bad_uri, None).await?;
        assert_eq!(st_bad, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn insert_raw_ta(
    pool: &PgPool,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    passing_score: Option<i32>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    let sql = if deleted {
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id, passing_score, deleted_at)
         VALUES ($1, $2, $3, $4, $5, now()) RETURNING id"
    } else {
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id, passing_score)
         VALUES ($1, $2, $3, $4, $5) RETURNING id"
    };
    sqlx::query_scalar(sql)
        .bind(employee_id)
        .bind(classroom_id)
        .bind(subject_id)
        .bind(semester_id)
        .bind(passing_score)
        .fetch_one(pool)
        .await
}

async fn seed_internal_supervisors(
    pool: &PgPool,
    c1: Uuid,
    c2: Uuid,
    sem_even: Uuid,
    emp2: Uuid,
    emp3: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3)",
    )
    .bind(c1)
    .bind(emp2)
    .bind(sem_even)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id, deleted_at)
         VALUES ($1, $2, $3, now())",
    )
    .bind(c2)
    .bind(emp3)
    .bind(sem_even)
    .execute(pool)
    .await?;
    Ok(())
}

struct InternalBaseSeed {
    y1: Uuid,
    sem_odd: Uuid,
    sem_even: Uuid,
    sem_prev: Uuid,
    c1: Uuid,
    c2: Uuid,
    c_y2: Uuid,
    subj1: Uuid,
    subj2: Uuid,
}

async fn seed_internal_base(pool: &PgPool) -> Result<InternalBaseSeed, sqlx::Error> {
    let y1 = insert_year(pool, "2025/2026", 2025, true).await?;
    let y2 = insert_year(pool, "2024/2025", 2024, false).await?;
    let g7 = insert_grade(pool, 7, "Kelas VII").await?;
    let sem_odd = insert_semester(pool, y1, "Ganjil", 1, true).await?;
    let sem_even = insert_semester(pool, y1, "Genap", 2, false).await?;
    let sem_prev = insert_semester(pool, y2, "Ganjil Lama", 1, false).await?;
    let c1 = insert_classroom(pool, y1, g7, "VII-A", Some("7A")).await?;
    let c2 = insert_classroom(pool, y1, g7, "VII-B", Some("7B")).await?;
    let c_y2 = insert_classroom(pool, y2, g7, "OLD-A", Some("Old A")).await?;
    let subj1 = insert_subject(pool, Some("MTK"), "Matematika").await?;
    let subj2 = insert_subject(pool, Some("IPA"), "IPA").await?;
    Ok(InternalBaseSeed {
        y1,
        sem_odd,
        sem_even,
        sem_prev,
        c1,
        c2,
        c_y2,
        subj1,
        subj2,
    })
}

async fn seed_internal_fixture(
    pool: &PgPool,
    app: &TestApp,
) -> Result<InternalFixture, sqlx::Error> {
    let b = seed_internal_base(pool).await?;
    let (emp1, emp1_user) = seed_employee(app, "198101", "guru.ali", "Ustadz Ali").await;
    let (emp2, emp3, emp_orphan) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    let ta1 = insert_raw_ta(pool, emp1, b.c1, b.subj1, b.sem_odd, Some(78), false).await?;
    insert_raw_ta(pool, emp1, b.c1, b.subj2, b.sem_odd, None, false).await?;
    insert_raw_ta(pool, emp1, b.c2, b.subj1, b.sem_odd, None, false).await?;
    insert_raw_ta(pool, emp3, b.c_y2, b.subj1, b.sem_prev, None, false).await?;
    let ta_orphan = insert_raw_ta(pool, emp_orphan, b.c2, b.subj2, b.sem_odd, None, false).await?;
    let ta_deleted = insert_raw_ta(pool, emp1, b.c2, b.subj2, b.sem_odd, None, true).await?;
    seed_internal_supervisors(pool, b.c1, b.c2, b.sem_even, emp2, emp3).await?;

    Ok(InternalFixture {
        y1: b.y1,
        sem1a: b.sem_odd,
        c1: b.c1,
        subj1: b.subj1,
        ta1,
        ta_orphan,
        ta_deleted,
        emp1,
        emp1_user,
        emp2,
        emp_orphan,
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn teaching_assignments_6_internal_endpoints_and_zero_overfetch(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    let fx = seed_internal_fixture(&pool, &app).await?;
    assert_internal_by_ids_guards(&app).await?;
    assert_internal_by_ids_and_by_employee(&app, &fx).await?;

    app.employee_lookup.set_fail_503(true);
    app.profile_lookup.set_fail_503(true);
    let employee_before = app.employee_lookup.call_count();
    let prof_before = app.profile_lookup.call_count();

    assert_internal_employee_ids_and_load(&app, &fx).await?;
    assert_internal_find(&app, &fx).await?;
    assert_internal_exists_and_bad_uuids(&app, &fx).await?;

    assert_eq!(
        (
            app.employee_lookup.call_count(),
            app.profile_lookup.call_count()
        ),
        (employee_before, prof_before)
    );
    app.employee_lookup.set_fail_503(false);
    app.profile_lookup.set_fail_503(false);
    Ok(())
}
