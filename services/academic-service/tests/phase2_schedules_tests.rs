mod common;

use axum::http::{Method, StatusCode};
use common::semester_types::insert_semester_type;
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use academic_service::clients::employee_lookup::EmployeeRef;
use academic_service::clients::student_lookup::StudentRef;
use service_kit::identity::Identity;
use service_kit::profiles::NameProfile;

async fn grant_all_perms(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity
        .grant("read", &["time-slots.read", "schedules.read"])
        .await;
    app.identity
        .grant("read_own_only", &["schedules.read-own"])
        .await;
    app.identity
        .grant(
            "admin",
            &[
                "time-slots.read",
                "time-slots.create",
                "time-slots.update",
                "time-slots.delete",
                "schedules.read",
                "schedules.read-own",
                "schedules.create",
                "schedules.update",
                "schedules.delete",
            ],
        )
        .await;
}

async fn grant_user(app: &TestApp, token: &str, user_id: Uuid, perms: &[&str]) {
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

async fn seed_employee(app: &TestApp, nip: &str, username: &str, name: &str) -> (Uuid, Uuid) {
    let emp_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    app.employee_lookup
        .insert(EmployeeRef {
            id: emp_id,
            user_id,
            nip: Some(nip.to_owned()),
        })
        .await;
    app.profile_lookup
        .insert(NameProfile {
            avatar_storage_key: None,
            user_id,
            username: username.to_owned(),
            is_active: true,
            name: name.to_owned(),
        })
        .await;
    (emp_id, user_id)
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
    let type_id = insert_semester_type(pool, type_name, sequence).await?;
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active)
         VALUES ($1, $2, $3) RETURNING id",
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
    is_active: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active)
         VALUES ($1, $2, $3, $4, 30, $5) RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .bind(name)
    .bind(is_active)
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

async fn insert_ta(
    pool: &PgPool,
    id: Option<Uuid>,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    if let Some(fixed_id) = id {
        sqlx::query_scalar(
            "INSERT INTO teaching_assignments (id, employee_id, classroom_id, subject_id, semester_id)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(fixed_id)
        .bind(employee_id)
        .bind(classroom_id)
        .bind(subject_id)
        .bind(semester_id)
        .fetch_one(pool)
        .await
    } else {
        sqlx::query_scalar(
            "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(employee_id)
        .bind(classroom_id)
        .bind(subject_id)
        .bind(semester_id)
        .fetch_one(pool)
        .await
    }
}

async fn insert_slot_type(
    pool: &PgPool,
    code: &str,
    name: &str,
    is_lesson: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO time_slot_types (code, name, is_lesson) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(code)
    .bind(name)
    .bind(is_lesson)
    .fetch_one(pool)
    .await
}

async fn insert_slot(
    pool: &PgPool,
    type_id: Uuid,
    name: &str,
    start: &str,
    end: &str,
    order: i32,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO time_slots (type_id, name, start_time, end_time, \"order\")
         VALUES ($1, $2, $3::time, $4::time, $5) RETURNING id",
    )
    .bind(type_id)
    .bind(name)
    .bind(start)
    .bind(end)
    .bind(order)
    .fetch_one(pool)
    .await
}

async fn insert_schedule(
    pool: &PgPool,
    ta_id: Uuid,
    slot_id: Uuid,
    day: &str,
    room: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(ta_id)
    .bind(slot_id)
    .bind(day)
    .bind(room)
    .fetch_one(pool)
    .await
}

fn parse_uuid(val: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = val.as_str().ok_or("expected uuid string")?;
    Ok(Uuid::parse_str(raw)?)
}

async fn assert_time_slot_types_auth_and_validation(app: &TestApp) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/time-slots/types",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_forbid, _) = app
        .bearer(Method::GET, "/time-slots/types", "none", None)
        .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);
    let (st_no_create, _) = app
        .bearer(
            Method::POST,
            "/time-slots/types",
            "read",
            Some(json!({ "code": "LESSON", "name": "Pelajaran" })),
        )
        .await?;
    assert_eq!(st_no_create, StatusCode::FORBIDDEN);

    for bad in [
        json!({ "code": "  ", "name": "Pelajaran" }),
        json!({ "code": "A".repeat(31), "name": "Pelajaran" }),
        json!({ "code": "X", "name": "  " }),
        json!({ "code": "X", "name": "A".repeat(101) }),
        json!({ "code": "X", "name": "P", "days": ["MONDAY", "MONDAY"] }),
        json!({ "code": "X", "name": "P", "defaultDurationMinutes": 0 }),
        json!({ "code": "X", "name": "P", "defaultDurationMinutes": 601 }),
    ] {
        let (st, _) = app
            .bearer(Method::POST, "/time-slots/types", "admin", Some(bad))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn create_two_time_slot_types(
    app: &TestApp,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (st_l, body_l) = app
        .bearer(
            Method::POST,
            "/time-slots/types",
            "admin",
            Some(json!({ "code": "LESSON", "name": "Pelajaran" })),
        )
        .await?;
    assert_eq!(st_l, StatusCode::CREATED);
    assert_eq!(
        (
            &body_l["data"]["isLesson"],
            &body_l["data"]["days"],
            &body_l["data"]["defaultDurationMinutes"],
        ),
        (&json!(true), &json!([]), &json!(40))
    );
    let (st_c, body_c) = app
        .bearer(
            Method::POST,
            "/time-slots/types",
            "admin",
            Some(json!({
                "code": "CEREMONY",
                "name": "Upacara",
                "isLesson": false,
                "days": ["MONDAY", "FRIDAY"],
                "defaultDurationMinutes": 45
            })),
        )
        .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let (st_dup, _) = app
        .bearer(
            Method::POST,
            "/time-slots/types",
            "admin",
            Some(json!({ "code": "LESSON", "name": "Duplikat" })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    Ok((
        parse_uuid(&body_l["data"]["id"])?,
        parse_uuid(&body_c["data"]["id"])?,
    ))
}

async fn assert_time_slot_types_patch_and_delete(
    app: &TestApp,
    ceremony_type_id: Uuid,
) -> TestResult {
    let (st_list, body_list) = app
        .bearer(Method::GET, "/time-slots/types", "read", None)
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(
        (&body_list["data"][0]["code"], &body_list["data"][1]["code"]),
        (&json!("CEREMONY"), &json!("LESSON"))
    );
    let uri = format!("/time-slots/types/{ceremony_type_id}");
    let (st_self, body_self) = app
        .bearer(
            Method::PATCH,
            &uri,
            "admin",
            Some(json!({ "code": "CEREMONY", "defaultDurationMinutes": 30 })),
        )
        .await?;
    assert_eq!(st_self, StatusCode::OK);
    assert_eq!(body_self["data"]["defaultDurationMinutes"], json!(30));
    let (st_col, _) = app
        .bearer(
            Method::PATCH,
            &uri,
            "admin",
            Some(json!({ "code": "LESSON" })),
        )
        .await?;
    assert_eq!(st_col, StatusCode::CONFLICT);
    let (st_del, _) = app.bearer(Method::DELETE, &uri, "admin", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    let (st_404, _) = app.bearer(Method::DELETE, &uri, "admin", None).await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    let (st_re, _) = app
        .bearer(
            Method::POST,
            "/time-slots/types",
            "admin",
            Some(json!({ "code": "CEREMONY", "name": "Upacara Baru" })),
        )
        .await?;
    assert_eq!(st_re, StatusCode::CREATED);
    Ok(())
}

async fn assert_time_slots_bad_inputs(app: &TestApp, lesson_type_id: Uuid) -> TestResult {
    for bad in [
        json!({ "name": "J1", "startTime": "1970-01-01T07:00:00.000Z", "endTime": "07:40", "order": 1, "typeId": lesson_type_id }),
        json!({ "name": "J1", "startTime": "07:00", "endTime": "24:00", "order": 1, "typeId": lesson_type_id }),
        json!({ "name": "J1", "startTime": "07:40", "endTime": "07:40", "order": 1, "typeId": lesson_type_id }),
        json!({ "name": "J1", "startTime": "08:00", "endTime": "07:30", "order": 1, "typeId": lesson_type_id }),
        json!({ "name": "J1", "startTime": "07:00", "endTime": "07:40", "order": 0, "typeId": lesson_type_id }),
        json!({ "name": "  ", "startTime": "07:00", "endTime": "07:40", "order": 1, "typeId": lesson_type_id }),
    ] {
        let (st, _) = app
            .bearer(Method::POST, "/time-slots", "admin", Some(bad))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    let (st_nf, _) = app
        .bearer(
            Method::POST,
            "/time-slots",
            "admin",
            Some(json!({
                "name": "J1", "startTime": "07:00", "endTime": "07:40",
                "order": 1, "typeId": Uuid::new_v4()
            })),
        )
        .await?;
    assert_eq!(st_nf, StatusCode::NOT_FOUND);
    Ok(())
}

async fn create_two_time_slots(
    app: &TestApp,
    lesson_type_id: Uuid,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (st2, b2) = app
        .bearer(
            Method::POST,
            "/time-slots",
            "admin",
            Some(json!({
                "name": "Jam ke-2", "startTime": "07:40", "endTime": "08:20",
                "order": 2, "typeId": lesson_type_id
            })),
        )
        .await?;
    assert_eq!(st2, StatusCode::CREATED);
    let (st1, b1) = app
        .bearer(
            Method::POST,
            "/time-slots",
            "admin",
            Some(json!({
                "name": "Jam ke-1", "startTime": "07:00", "endTime": "07:40",
                "order": 1, "typeId": lesson_type_id
            })),
        )
        .await?;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(
        (
            &b1["data"]["startTime"],
            &b1["data"]["endTime"],
            &b1["data"]["type"]["code"]
        ),
        (&json!("07:00"), &json!("07:40"), &json!("LESSON"))
    );
    let (st_dup, _) = app
        .bearer(
            Method::POST,
            "/time-slots",
            "admin",
            Some(json!({
                "name": "Dup", "startTime": "08:20", "endTime": "09:00",
                "order": 1, "typeId": lesson_type_id
            })),
        )
        .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    Ok((
        parse_uuid(&b1["data"]["id"])?,
        parse_uuid(&b2["data"]["id"])?,
    ))
}

async fn assert_time_slots_list(app: &TestApp, slot1: Uuid, slot2: Uuid) -> TestResult {
    let (st_list, body_list) = app.bearer(Method::GET, "/time-slots", "read", None).await?;
    let (st_get, body_get) = app
        .bearer(Method::GET, &format!("/time-slots/{slot1}"), "read", None)
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(
        body_list["meta"],
        json!({ "total": 2, "page": 1, "limit": 10 })
    );
    assert_eq!(
        (&body_list["data"][0]["id"], &body_list["data"][1]["id"]),
        (&json!(slot1), &json!(slot2))
    );
    assert_eq!(
        (st_get, &body_get["data"]["startTime"]),
        (StatusCode::OK, &json!("07:00"))
    );
    Ok(())
}

async fn assert_time_slots_patch(app: &TestApp, slot2: Uuid) -> TestResult {
    let uri2 = format!("/time-slots/{slot2}");
    let (st_bad, _) = app
        .bearer(
            Method::PATCH,
            &uri2,
            "admin",
            Some(json!({ "startTime": "08:30" })),
        )
        .await?;
    let (st_ok, body_ok) = app
        .bearer(
            Method::PATCH,
            &uri2,
            "admin",
            Some(json!({ "endTime": "08:30", "order": 2 })),
        )
        .await?;
    let (st_dup, _) = app
        .bearer(Method::PATCH, &uri2, "admin", Some(json!({ "order": 1 })))
        .await?;
    assert_eq!(
        (st_bad, st_ok, st_dup),
        (
            StatusCode::BAD_REQUEST,
            StatusCode::OK,
            StatusCode::CONFLICT
        )
    );
    assert_eq!(
        (&body_ok["data"]["startTime"], &body_ok["data"]["endTime"]),
        (&json!("07:40"), &json!("08:30"))
    );
    Ok(())
}

async fn assert_time_slot_delete_guards(
    app: &TestApp,
    pool: &PgPool,
    lesson_type_id: Uuid,
    slot1: Uuid,
) -> TestResult {
    let (st_type_use, _) = app
        .bearer(
            Method::DELETE,
            &format!("/time-slots/types/{lesson_type_id}"),
            "admin",
            None,
        )
        .await?;
    assert_eq!(st_type_use, StatusCode::CONFLICT);
    let y = insert_year(pool, "2025/2026", 2025, true).await?;
    let g = insert_grade(pool, 7, "Kelas VII").await?;
    let sem = insert_semester(pool, y, "Ganjil", 1, true).await?;
    let cls = insert_classroom(pool, y, g, "VII-A", Some("7A"), true).await?;
    let subj = insert_subject(pool, Some("MTK"), "Matematika").await?;
    let ta = insert_ta(pool, None, Uuid::new_v4(), cls, subj, sem).await?;
    let sch_id = insert_schedule(pool, ta, slot1, "MONDAY", None).await?;
    let uri1 = format!("/time-slots/{slot1}");
    let (st_use, _) = app.bearer(Method::DELETE, &uri1, "admin", None).await?;
    assert_eq!(st_use, StatusCode::CONFLICT);
    sqlx::query("UPDATE schedules SET deleted_at = now() WHERE id = $1")
        .bind(sch_id)
        .execute(pool)
        .await?;
    let (st_del, _) = app.bearer(Method::DELETE, &uri1, "admin", None).await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn time_slots_and_types_strict_hh_mm_and_delete_guards(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_all_perms(&app).await;
    assert_time_slot_types_auth_and_validation(&app).await?;
    let (lesson_type_id, ceremony_type_id) = create_two_time_slot_types(&app).await?;
    assert_time_slot_types_patch_and_delete(&app, ceremony_type_id).await?;
    assert_time_slots_bad_inputs(&app, lesson_type_id).await?;
    let (slot1, slot2) = create_two_time_slots(&app, lesson_type_id).await?;
    assert_time_slots_list(&app, slot1, slot2).await?;
    assert_time_slots_patch(&app, slot2).await?;
    assert_time_slot_delete_guards(&app, &pool, lesson_type_id, slot1).await
}

struct CrudFixture {
    s1: Uuid,
    c1: Uuid,
    c2: Uuid,
    mtk: Uuid,
    ta_c1_ipa: Uuid,
    ta_c2_emp1: Uuid,
    ta_hist: Uuid,
    slot1: Uuid,
    slot2: Uuid,
    emp1_user: Uuid,
}

async fn seed_crud_periods_and_classes(
    pool: &PgPool,
) -> Result<(Uuid, Uuid, Uuid, Uuid, Uuid), sqlx::Error> {
    let y2 = insert_year(pool, "2025/2026", 2025, true).await?;
    let y1 = insert_year(pool, "2024/2025", 2024, false).await?;
    let g7 = insert_grade(pool, 7, "Kelas VII").await?;
    let s2 = insert_semester(pool, y2, "Ganjil", 1, true).await?;
    let s1 = insert_semester(pool, y1, "Ganjil Lama", 1, false).await?;
    let c1 = insert_classroom(pool, y2, g7, "VII-A", Some("7A"), true).await?;
    let c2 = insert_classroom(pool, y2, g7, "VII-B", Some("7B"), true).await?;
    let c_old = insert_classroom(pool, y1, g7, "OLD-A", Some("Old"), true).await?;
    Ok((s2, s1, c1, c2, c_old))
}

async fn seed_crud_fixture(app: &TestApp, pool: &PgPool) -> Result<CrudFixture, sqlx::Error> {
    let (s2, s1, c1, c2, c_old) = seed_crud_periods_and_classes(pool).await?;
    let mtk = insert_subject(pool, Some("MTK"), "Matematika").await?;
    let ipa = insert_subject(pool, Some("IPA"), "IPA").await?;
    let (emp1, emp1_user) = seed_employee(app, "198101", "guru.ali", "Ustadz Ali").await;
    let (emp2, _) = seed_employee(app, "198102", "guru.siti", "Ustadzah Siti").await;
    insert_ta(pool, None, emp1, c1, mtk, s2).await?;
    let ta_c1_ipa = insert_ta(pool, None, emp2, c1, ipa, s2).await?;
    let ta_c2_emp1 = insert_ta(pool, None, emp1, c2, mtk, s2).await?;
    let ta_hist = insert_ta(pool, None, emp1, c_old, mtk, s1).await?;
    let ttype = insert_slot_type(pool, "LESSON", "Pelajaran", true).await?;
    let slot1 = insert_slot(pool, ttype, "Jam ke-1", "07:00", "07:40", 1).await?;
    let slot2 = insert_slot(pool, ttype, "Jam ke-2", "07:40", "08:20", 2).await?;
    Ok(CrudFixture {
        s1,
        c1,
        c2,
        mtk,
        ta_c1_ipa,
        ta_c2_emp1,
        ta_hist,
        slot1,
        slot2,
        emp1_user,
    })
}

async fn put_tuesday_lesson(
    app: &TestApp,
    fx: &CrudFixture,
    classroom_id: Uuid,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let lessons = json!([{ "timeSlotId": fx.slot1, "subjectId": fx.mtk }]);
    app.bearer(
        Method::PUT,
        &format!("/schedules/by-classroom/{classroom_id}/batch"),
        "admin",
        Some(json!({ "day": "TUESDAY", "lessons": lessons })),
    )
    .await
}

async fn assert_single_schedule_writes_are_gone(
    app: &TestApp,
    pool: &PgPool,
    fx: &CrudFixture,
) -> TestResult {
    let single =
        json!({ "teachingAssignmentId": fx.ta_c1_ipa, "timeSlotId": fx.slot1, "day": "TUESDAY" });
    let (st_post, _) = app
        .bearer(Method::POST, "/schedules", "admin", Some(single))
        .await?;
    let stored: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM schedules")
        .fetch_one(pool)
        .await?;
    assert_eq!((st_post, stored), (StatusCode::METHOD_NOT_ALLOWED, 0));

    let (st_put, _) = put_tuesday_lesson(app, fx, fx.c1).await?;
    assert_eq!(st_put, StatusCode::OK);
    let id: Uuid = sqlx::query_scalar("SELECT id FROM schedules")
        .fetch_one(pool)
        .await?;
    let uri = format!("/schedules/{id}");
    let (st_patch, _) = app
        .bearer(
            Method::PATCH,
            &uri,
            "admin",
            Some(json!({ "day": "FRIDAY" })),
        )
        .await?;
    let (st_del, _) = app.bearer(Method::DELETE, &uri, "admin", None).await?;
    let (st_get, body) = app.bearer(Method::GET, &uri, "admin", None).await?;
    assert_eq!(
        (st_patch, st_del, st_get),
        (
            StatusCode::METHOD_NOT_ALLOWED,
            StatusCode::METHOD_NOT_ALLOWED,
            StatusCode::OK
        )
    );
    assert_eq!(
        (
            &body["data"]["day"],
            &body["data"]["timeSlot"]["startTime"],
            &body["data"]["timeSlot"]["endTime"],
            &body["data"]["teachingAssignment"]["employee"]["user"]["profile"]["name"],
        ),
        (
            &json!("TUESDAY"),
            &json!("07:00"),
            &json!("07:40"),
            &json!("Ustadz Ali"),
        )
    );
    Ok(())
}

async fn assert_missing_schedule_is_named(app: &TestApp) -> TestResult {
    let uri = format!("/schedules/{}", Uuid::new_v4());
    let (status, body) = app.bearer(Method::GET, &uri, "admin", None).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "SCHEDULE_NOT_FOUND");
    Ok(())
}

async fn assert_teacher_conflict_and_ordering(
    app: &TestApp,
    pool: &PgPool,
    fx: &CrudFixture,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    insert_schedule(pool, fx.ta_c1_ipa, fx.slot2, "MONDAY", None).await?;
    insert_schedule(pool, fx.ta_c2_emp1, fx.slot2, "FRIDAY", None).await?;
    let hist_sch = insert_schedule(pool, fx.ta_hist, fx.slot1, "MONDAY", None).await?;
    let (st_clash, b_clash) = put_tuesday_lesson(app, fx, fx.c2).await?;
    assert_eq!(st_clash, StatusCode::CONFLICT);
    assert_eq!(b_clash["code"], "TEACHER_SCHEDULE_CONFLICT");
    assert_eq!(b_clash["data"]["teacherName"], "Ustadz Ali");
    let (st_all, b_all) = app.bearer(Method::GET, "/schedules", "read", None).await?;
    assert_eq!(
        (st_all, &b_all["meta"]["total"]),
        (StatusCode::OK, &json!(3))
    );
    let days: Vec<&str> = b_all["data"]
        .as_array()
        .ok_or("missing data")?
        .iter()
        .filter_map(|row| row["day"].as_str())
        .collect();
    assert_eq!(days, vec!["MONDAY", "TUESDAY", "FRIDAY"]);
    Ok(hist_sch)
}

async fn assert_schedule_historical_and_classroom(
    app: &TestApp,
    fx: &CrudFixture,
    hist_sch: Uuid,
) -> TestResult {
    let (st_ta, b_ta) = app
        .bearer(
            Method::GET,
            &format!("/schedules?teachingAssignmentId={}", fx.ta_hist),
            "read",
            None,
        )
        .await?;
    let (st_sem1, b_sem1) = app
        .bearer(
            Method::GET,
            &format!("/schedules?semesterId={}", fx.s1),
            "read",
            None,
        )
        .await?;
    let (st_cls, b_cls) = app
        .bearer(
            Method::GET,
            &format!("/schedules/by-classroom/{}", fx.c1),
            "read",
            None,
        )
        .await?;
    assert_eq!(
        (
            st_ta,
            &b_ta["meta"]["total"],
            &b_ta["data"][0]["id"],
            st_sem1,
            &b_sem1["meta"]["total"]
        ),
        (
            StatusCode::OK,
            &json!(1),
            &json!(hist_sch),
            StatusCode::OK,
            &json!(1)
        )
    );
    assert_eq!(
        (st_cls, b_cls["data"].as_array().map(Vec::len)),
        (StatusCode::OK, Some(2))
    );
    Ok(())
}

async fn assert_schedule_me_dual_role(app: &TestApp, fx: &CrudFixture) -> TestResult {
    let student_id = Uuid::new_v4();
    app.student_lookup
        .insert_student(StudentRef {
            id: student_id,
            user_id: fx.emp1_user,
            nis: "2025001".to_owned(),
            ..StudentRef::default()
        })
        .await;
    app.student_lookup
        .set_active_classroom(student_id, fx.c1)
        .await;
    grant_user(app, "dual_me", fx.emp1_user, &["schedules.read-own"]).await;
    let (st_forbid, _) = app
        .bearer(Method::GET, "/schedules/me", "read", None)
        .await?;
    let (st_me, b_me) = app
        .bearer(Method::GET, "/schedules/me", "dual_me", None)
        .await?;
    assert_eq!(
        (
            st_forbid,
            st_me,
            b_me["data"]["classroom"].as_array().map(Vec::len),
            b_me["data"]["teaching"].as_array().map(Vec::len),
            &b_me["data"]["teaching"][1]["teachingAssignment"]["classroom"]["id"],
        ),
        (
            StatusCode::FORBIDDEN,
            StatusCode::OK,
            Some(2),
            Some(2),
            &json!(fx.c2)
        )
    );
    Ok(())
}

async fn assert_schedule_me_empty_and_no_active_semester(
    app: &TestApp,
    pool: &PgPool,
    classroom_id: Uuid,
) -> TestResult {
    let (st_unmapped, b_unmapped) = app
        .bearer(Method::GET, "/schedules/me", "read_own_only", None)
        .await?;
    assert_eq!(st_unmapped, StatusCode::OK);
    assert_eq!(
        b_unmapped["data"],
        json!({ "classroom": [], "teaching": [] })
    );
    app.employee_lookup.set_fail_503(true);
    let (st_503, _) = app
        .bearer(Method::GET, "/schedules/me", "read_own_only", None)
        .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    app.employee_lookup.set_fail_503(false);
    sqlx::query("UPDATE semesters SET is_active = false")
        .execute(pool)
        .await?;
    let (st_empty, b_empty) = app
        .bearer(
            Method::GET,
            &format!("/schedules/by-classroom/{classroom_id}"),
            "read",
            None,
        )
        .await?;
    assert_eq!((st_empty, &b_empty["data"]), (StatusCode::OK, &json!([])));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn single_schedule_writes_are_gone_and_reads_keep_history_and_me(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_all_perms(&app).await;
    let fx = seed_crud_fixture(&app, &pool).await?;
    assert_single_schedule_writes_are_gone(&app, &pool, &fx).await?;
    assert_missing_schedule_is_named(&app).await?;
    let hist_sch = assert_teacher_conflict_and_ordering(&app, &pool, &fx).await?;
    assert_schedule_historical_and_classroom(&app, &fx, hist_sch).await?;
    assert_schedule_me_dual_role(&app, &fx).await?;
    assert_schedule_me_empty_and_no_active_semester(&app, &pool, fx.c1).await
}

#[sqlx::test(migrations = "./migrations")]
async fn replacing_teacher_rejects_a_live_conflict_in_the_same_semester(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    app.identity
        .grant("editor", &["teaching-assignments.update"])
        .await;
    let fx = seed_crud_fixture(&app, &pool).await?;
    let (teacher, replacement): (Uuid, Uuid) = sqlx::query_as(
        "SELECT a.employee_id, b.employee_id FROM teaching_assignments a
         CROSS JOIN teaching_assignments b WHERE a.id = $1 AND b.id = $2",
    )
    .bind(fx.ta_c1_ipa)
    .bind(fx.ta_c2_emp1)
    .fetch_one(&pool)
    .await?;
    insert_schedule(&pool, fx.ta_c1_ipa, fx.slot1, "MONDAY", None).await?;
    insert_schedule(&pool, fx.ta_hist, fx.slot1, "MONDAY", None).await?;
    insert_schedule(&pool, fx.ta_c2_emp1, fx.slot2, "MONDAY", None).await?;
    insert_schedule(&pool, fx.ta_c2_emp1, fx.slot1, "TUESDAY", None).await?;
    let uri = format!("/teaching-assignments/{}", fx.ta_c1_ipa);
    let patch = |id| {
        app.bearer(
            Method::PATCH,
            &uri,
            "editor",
            Some(json!({ "employeeId": id })),
        )
    };
    assert_eq!(patch(replacement).await?.0, StatusCode::OK);
    assert_eq!(patch(teacher).await?.0, StatusCode::OK);

    insert_schedule(&pool, fx.ta_c2_emp1, fx.slot1, "MONDAY", None).await?;
    let (status, body) = patch(replacement).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "TEACHER_SCHEDULE_CONFLICT");
    assert_eq!(
        body["data"],
        json!({
            "teacherName": "Ustadz Ali", "subjectName": "Matematika",
            "classroomCode": "VII-B", "day": "MONDAY", "timeSlotName": "Jam ke-1"
        })
    );
    let stored: Uuid =
        sqlx::query_scalar("SELECT employee_id FROM teaching_assignments WHERE id = $1")
            .bind(fx.ta_c1_ipa)
            .fetch_one(&pool)
            .await?;
    assert_eq!(stored, teacher);
    Ok(())
}

struct BatchFixture {
    s1_prev: Uuid,
    s2_active: Uuid,
    c1: Uuid,
    c_inactive: Uuid,
    c_old_year: Uuid,
    mtk: Uuid,
    ipa: Uuid,
    bio: Uuid,
    no_teacher_subj: Uuid,
    slot1: Uuid,
    slot2: Uuid,
    slot3_non_lesson: Uuid,
    s1_prev_sch: Uuid,
    s2_orig_sch: Uuid,
    emp3_winner: Uuid,
}

struct BatchBase {
    s1_prev: Uuid,
    s2_active: Uuid,
    c1: Uuid,
    c2: Uuid,
    c3: Uuid,
    c_inactive: Uuid,
    c_old_year: Uuid,
    mtk: Uuid,
    ipa: Uuid,
    bio: Uuid,
    no_teacher_subj: Uuid,
}

async fn seed_batch_base(pool: &PgPool) -> Result<BatchBase, sqlx::Error> {
    let y2 = insert_year(pool, "2025/2026", 2025, true).await?;
    let y1 = insert_year(pool, "2024/2025", 2024, false).await?;
    let g7 = insert_grade(pool, 7, "Kelas VII").await?;
    let s1_prev = insert_semester(pool, y2, "Ganjil", 1, false).await?;
    let s2_active = insert_semester(pool, y2, "Genap", 2, true).await?;
    let c1 = insert_classroom(pool, y2, g7, "VII-A", Some("7A"), true).await?;
    let c2 = insert_classroom(pool, y2, g7, "VII-B", Some("7B"), true).await?;
    let c3 = insert_classroom(pool, y2, g7, "VII-C", Some("7C"), true).await?;
    let c_inactive = insert_classroom(pool, y2, g7, "VII-D", Some("7D"), false).await?;
    let c_old_year = insert_classroom(pool, y1, g7, "OLD-A", None, true).await?;
    let mtk = insert_subject(pool, Some("MTK"), "Matematika").await?;
    let ipa = insert_subject(pool, Some("IPA"), "IPA").await?;
    let bio = insert_subject(pool, Some("BIO"), "Biologi").await?;
    let no_teacher_subj = insert_subject(pool, Some("SEN"), "Seni").await?;
    Ok(BatchBase {
        s1_prev,
        s2_active,
        c1,
        c2,
        c3,
        c_inactive,
        c_old_year,
        mtk,
        ipa,
        bio,
        no_teacher_subj,
    })
}

async fn seed_batch_slots(pool: &PgPool) -> Result<(Uuid, Uuid, Uuid), sqlx::Error> {
    let t_lesson = insert_slot_type(pool, "LESSON", "Pelajaran", true).await?;
    let t_ceremony = insert_slot_type(pool, "CEREMONY", "Upacara", false).await?;
    let slot1 = insert_slot(pool, t_lesson, "Jam 1", "07:00", "07:40", 1).await?;
    let slot2 = insert_slot(pool, t_lesson, "Jam 2", "07:40", "08:20", 2).await?;
    let slot3 = insert_slot(pool, t_ceremony, "Upacara", "08:20", "09:00", 3).await?;
    Ok((slot1, slot2, slot3))
}

async fn seed_batch_tas(
    pool: &PgPool,
    b: &BatchBase,
    emp1: Uuid,
    emp2: Uuid,
    emp3_winner: Uuid,
) -> Result<(Uuid, Uuid, Uuid), sqlx::Error> {
    let ta_c1_mtk_s1 = insert_ta(pool, None, emp1, b.c1, b.mtk, b.s1_prev).await?;
    let ta_c1_mtk_s2 = insert_ta(pool, None, emp1, b.c1, b.mtk, b.s2_active).await?;
    insert_ta(pool, None, emp2, b.c1, b.ipa, b.s2_active).await?;
    let ta_c2_ipa_s2 = insert_ta(pool, None, emp2, b.c2, b.ipa, b.s2_active).await?;
    insert_ta(pool, Some(Uuid::from_u128(1)), emp1, b.c2, b.bio, b.s1_prev).await?;
    insert_ta(
        pool,
        Some(Uuid::from_u128(10)),
        emp3_winner,
        b.c2,
        b.bio,
        b.s2_active,
    )
    .await?;
    insert_ta(
        pool,
        Some(Uuid::from_u128(20)),
        emp1,
        b.c3,
        b.bio,
        b.s2_active,
    )
    .await?;
    Ok((ta_c1_mtk_s1, ta_c1_mtk_s2, ta_c2_ipa_s2))
}

async fn seed_batch_fixture(app: &TestApp, pool: &PgPool) -> Result<BatchFixture, sqlx::Error> {
    let b = seed_batch_base(pool).await?;
    let (emp1, _) = seed_employee(app, "101", "g1", "Ustadz Ali").await;
    let (emp2, _) = seed_employee(app, "102", "g2", "Ustadz Budi").await;
    let (emp3_winner, _) = seed_employee(app, "103", "g3", "Ustadz Candra").await;
    let (ta_c1_mtk_s1, ta_c1_mtk_s2, ta_c2_ipa_s2) =
        seed_batch_tas(pool, &b, emp1, emp2, emp3_winner).await?;
    let (slot1, slot2, slot3_non_lesson) = seed_batch_slots(pool).await?;
    let s1_prev_sch = insert_schedule(pool, ta_c1_mtk_s1, slot1, "MONDAY", None).await?;
    let s2_orig_sch = insert_schedule(pool, ta_c1_mtk_s2, slot1, "MONDAY", Some("R-1")).await?;
    insert_schedule(pool, ta_c2_ipa_s2, slot2, "MONDAY", None).await?;

    Ok(BatchFixture {
        s1_prev: b.s1_prev,
        s2_active: b.s2_active,
        c1: b.c1,
        c_inactive: b.c_inactive,
        c_old_year: b.c_old_year,
        mtk: b.mtk,
        ipa: b.ipa,
        bio: b.bio,
        no_teacher_subj: b.no_teacher_subj,
        slot1,
        slot2,
        slot3_non_lesson,
        s1_prev_sch,
        s2_orig_sch,
        emp3_winner,
    })
}

async fn assert_batch_rollback_on_conflict(
    app: &TestApp,
    pool: &PgPool,
    fx: &BatchFixture,
) -> TestResult {
    let (st_conflict, body_conflict) = app
        .bearer(
            Method::PUT,
            &format!("/schedules/by-classroom/{}/batch", fx.c1),
            "admin",
            Some(json!({
                "day": "MONDAY",
                "lessons": [
                    { "timeSlotId": fx.slot1, "subjectId": fx.mtk },
                    { "timeSlotId": fx.slot2, "subjectId": fx.ipa }
                ]
            })),
        )
        .await?;
    assert_eq!(st_conflict, StatusCode::CONFLICT);
    assert_eq!(body_conflict["code"], "TEACHER_SCHEDULE_CONFLICT");
    assert_eq!(body_conflict["data"]["teacherName"], "Ustadz Budi");

    for id in [fx.s2_orig_sch, fx.s1_prev_sch] {
        let alive: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM schedules WHERE id = $1 AND deleted_at IS NULL)",
        )
        .bind(id)
        .fetch_one(pool)
        .await?;
        assert!(alive);
    }
    Ok(())
}

async fn assert_batch_validation_errors(app: &TestApp, fx: &BatchFixture) -> TestResult {
    let (st_404, _) = app
        .bearer(
            Method::PUT,
            &format!("/schedules/by-classroom/{}/batch", Uuid::new_v4()),
            "admin",
            Some(json!({ "day": "MONDAY", "lessons": [] })),
        )
        .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    for (cid, body) in [
        (fx.c_old_year, json!({ "day": "MONDAY", "lessons": [] })),
        (
            fx.c1,
            json!({
                "day": "MONDAY",
                "lessons": [
                    { "timeSlotId": fx.slot1, "subjectId": fx.mtk },
                    { "timeSlotId": fx.slot1, "subjectId": fx.bio }
                ]
            }),
        ),
        (
            fx.c1,
            json!({ "day": "MONDAY", "lessons": [{ "timeSlotId": Uuid::new_v4(), "subjectId": fx.mtk }] }),
        ),
        (
            fx.c1,
            json!({ "day": "MONDAY", "lessons": [{ "timeSlotId": fx.slot1, "subjectId": fx.no_teacher_subj }] }),
        ),
    ] {
        let (st, _) = app
            .bearer(
                Method::PUT,
                &format!("/schedules/by-classroom/{cid}/batch"),
                "admin",
                Some(body),
            )
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn assert_batch_requires_assignment(
    app: &TestApp,
    pool: &PgPool,
    fx: &BatchFixture,
) -> TestResult {
    let uri = format!("/schedules/by-classroom/{}/batch", fx.c1);
    let body = json!({
        "day": "MONDAY",
        "lessons": [
            { "timeSlotId": fx.slot1, "subjectId": fx.bio },
            { "timeSlotId": fx.slot3_non_lesson, "subjectId": fx.mtk }
        ]
    });
    let (status, error) = app
        .bearer(Method::PUT, &uri, "admin", Some(body.clone()))
        .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error["code"], "SUBJECT_HAS_NO_TEACHER");
    assert_eq!(error["data"]["subjectName"], "Biologi");
    let kept: bool = sqlx::query_scalar("SELECT deleted_at IS NULL FROM schedules WHERE id=$1")
        .bind(fx.s2_orig_sch)
        .fetch_one(pool)
        .await?;
    assert!(kept);
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM teaching_assignments WHERE classroom_id=$1 AND subject_id=$2 AND deleted_at IS NULL").bind(fx.c1).bind(fx.bio).fetch_one(pool).await?;
    assert_eq!(count, 0);
    insert_ta(pool, None, fx.emp3_winner, fx.c1, fx.bio, fx.s2_active).await?;
    let mut wrong = body.clone();
    wrong["lessons"][0]["teachingAssignmentId"] = json!(Uuid::from_u128(10));
    let (status, _) = app.bearer(Method::PUT, &uri, "admin", Some(wrong)).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (st_ok, body_ok) = app.bearer(Method::PUT, &uri, "admin", Some(body)).await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(body_ok["data"], json!({"created":2,"day":"MONDAY"}));
    Ok(())
}

async fn assert_batch_inactive_and_clear(app: &TestApp, fx: &BatchFixture) -> TestResult {
    let (st_inact, body_inact) = app
        .bearer(
            Method::PUT,
            &format!("/schedules/by-classroom/{}/batch", fx.c_inactive),
            "admin",
            Some(json!({ "day": "TUESDAY", "lessons": [] })),
        )
        .await?;
    let (st_clear, body_clear) = app
        .bearer(
            Method::PUT,
            &format!("/schedules/by-classroom/{}/batch", fx.c1),
            "admin",
            Some(json!({ "day": "MONDAY", "lessons": [] })),
        )
        .await?;
    assert_eq!(
        (st_inact, &body_inact["data"], st_clear, &body_clear["data"]),
        (
            StatusCode::OK,
            &json!({ "created": 0, "day": "TUESDAY" }),
            StatusCode::OK,
            &json!({ "created": 0, "day": "MONDAY" }),
        )
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schedules_batch_upsert_is_atomic_and_scoped_to_active_semester(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_all_perms(&app).await;
    let fx = seed_batch_fixture(&app, &pool).await?;
    assert_batch_rollback_on_conflict(&app, &pool, &fx).await?;
    assert_batch_validation_errors(&app, &fx).await?;
    assert_batch_requires_assignment(&app, &pool, &fx).await?;
    assert_batch_inactive_and_clear(&app, &fx).await?;

    let s1_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM schedules sch
         JOIN teaching_assignments ta ON ta.id = sch.teaching_assignment_id
         WHERE ta.classroom_id = $1 AND ta.semester_id = $2 AND sch.deleted_at IS NULL",
    )
    .bind(fx.c1)
    .bind(fx.s1_prev)
    .fetch_one(&pool)
    .await?;
    assert_eq!(s1_count, 1);

    sqlx::query("UPDATE semesters SET is_active = false")
        .execute(&pool)
        .await?;
    let (st_no_sem, body_no_sem) = app
        .bearer(
            Method::PUT,
            &format!("/schedules/by-classroom/{}/batch", fx.c1),
            "admin",
            Some(json!({ "day": "MONDAY", "lessons": [] })),
        )
        .await?;
    assert_eq!(
        (st_no_sem, &body_no_sem["code"]),
        (StatusCode::CONFLICT, &json!("NO_ACTIVE_SEMESTER"))
    );
    Ok(())
}

struct InternalFixture {
    c1: Uuid,
    emp1: Uuid,
    emp1_user: Uuid,
    ta1: Uuid,
    slot1: Uuid,
    sch1: Uuid,
    sch2: Uuid,
    sch_del: Uuid,
}

async fn seed_internal_schedules(
    pool: &PgPool,
    ta1: Uuid,
    ta_orphan: Uuid,
    ta_old: Uuid,
) -> Result<(Uuid, Uuid, Uuid, Uuid), sqlx::Error> {
    let ttype = insert_slot_type(pool, "LESSON", "Pelajaran", true).await?;
    let slot2 = insert_slot(pool, ttype, "Jam 2", "07:40", "08:20", 2).await?;
    let slot1 = insert_slot(pool, ttype, "Jam 1", "07:00", "07:40", 1).await?;
    let sch2 = insert_schedule(pool, ta_orphan, slot2, "MONDAY", None).await?;
    let sch1 = insert_schedule(pool, ta1, slot1, "MONDAY", Some("R-101")).await?;
    let sch_del = insert_schedule(pool, ta1, slot2, "TUESDAY", None).await?;
    sqlx::query("UPDATE schedules SET deleted_at = now() WHERE id = $1")
        .bind(sch_del)
        .execute(pool)
        .await?;
    insert_schedule(pool, ta_old, slot1, "MONDAY", None).await?;
    Ok((slot1, sch1, sch2, sch_del))
}

async fn seed_internal_fixture(
    app: &TestApp,
    pool: &PgPool,
) -> Result<InternalFixture, sqlx::Error> {
    let (s2, s1, c1, _, c_old) = seed_crud_periods_and_classes(pool).await?;
    let mtk = insert_subject(pool, Some("MTK"), "Matematika").await?;
    let ipa = insert_subject(pool, Some("IPA"), "IPA").await?;
    let (emp1, emp1_user) = seed_employee(app, "101", "g1", "Ustadz Ali").await;
    let ta1 = insert_ta(pool, None, emp1, c1, mtk, s2).await?;
    let ta_orphan = insert_ta(pool, None, Uuid::new_v4(), c1, ipa, s2).await?;
    let ta_old = insert_ta(pool, None, emp1, c_old, mtk, s1).await?;
    let (slot1, sch1, sch2, sch_del) =
        seed_internal_schedules(pool, ta1, ta_orphan, ta_old).await?;
    Ok(InternalFixture {
        c1,
        emp1,
        emp1_user,
        ta1,
        slot1,
        sch1,
        sch2,
        sch_del,
    })
}

async fn assert_internal_auth_and_validation(app: &TestApp, c1: Uuid, emp1: Uuid) -> TestResult {
    let (st_u1, _) = send_json(
        &app.router,
        Method::POST,
        "/schedules/by-ids",
        None,
        None,
        Some(json!({ "ids": [] })),
    )
    .await?;
    let (st_u2, _) = send_json(
        &app.router,
        Method::GET,
        &format!("/schedules/lessons?day=MONDAY&classroomId={c1}"),
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(
        (st_u1, st_u2),
        (StatusCode::UNAUTHORIZED, StatusCode::UNAUTHORIZED)
    );
    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (st_over, _) = app
        .internal(
            Method::POST,
            "/schedules/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);
    for bad_uri in [
        format!("/schedules/lessons?classroomId={c1}"),
        format!("/schedules/lessons?day=SUNDAY&classroomId={c1}"),
        "/schedules/lessons?day=MONDAY".to_owned(),
        format!("/schedules/lessons?day=MONDAY&classroomId={c1}&employeeId={emp1}"),
        "/schedules/lessons?day=MONDAY&classroomId=not-a-uuid".to_owned(),
    ] {
        let (st, _) = app.internal(Method::GET, &bad_uri, None).await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn assert_internal_by_ids_zero_http(app: &TestApp, fx: &InternalFixture) -> TestResult {
    app.employee_lookup.set_fail_503(true);
    app.profile_lookup.set_fail_503(true);
    let employee_calls_before = app.employee_lookup.call_count();
    let prof0 = app.profile_lookup.call_count();
    let (st_empty, b_empty) = app
        .internal(
            Method::POST,
            "/schedules/by-ids",
            Some(json!({ "ids": [] })),
        )
        .await?;
    assert_eq!((st_empty, &b_empty["data"]), (StatusCode::OK, &json!([])));
    let (st_ids, b_ids) = app
        .internal(
            Method::POST,
            "/schedules/by-ids",
            Some(json!({ "ids": [fx.sch1, fx.sch_del, Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(
        (st_ids, &b_ids["data"]),
        (
            StatusCode::OK,
            &json!([{ "id": fx.sch1, "teachingAssignmentId": fx.ta1, "timeSlotId": fx.slot1 }])
        )
    );
    assert_eq!(
        (
            app.employee_lookup.call_count(),
            app.profile_lookup.call_count()
        ),
        (employee_calls_before, prof0)
    );
    app.employee_lookup.set_fail_503(false);
    Ok(())
}

async fn assert_internal_lessons(app: &TestApp, fx: &InternalFixture) -> TestResult {
    let prof0 = app.profile_lookup.call_count();
    let (st_cls, b_cls) = app
        .internal(
            Method::GET,
            &format!("/schedules/lessons?day=MONDAY&classroomId={}", fx.c1),
            None,
        )
        .await?;
    assert_eq!(
        (st_cls, &b_cls["data"]),
        (
            StatusCode::OK,
            &json!([
                {
                    "id": fx.sch1, "startTime": "07:00", "endTime": "07:40", "order": 1,
                    "subjectName": "Matematika", "classroomCode": "VII-A",
                    "classroomGradeName": "Kelas VII", "employeeUserId": fx.emp1_user, "room": "R-101"
                },
                {
                    "id": fx.sch2, "startTime": "07:40", "endTime": "08:20", "order": 2,
                    "subjectName": "IPA", "classroomCode": "VII-A",
                    "classroomGradeName": "Kelas VII", "employeeUserId": null, "room": null
                }
            ])
        )
    );
    let (st_emp, b_emp) = app
        .internal(
            Method::GET,
            &format!("/schedules/lessons?day=MONDAY&employeeId={}", fx.emp1),
            None,
        )
        .await?;
    assert_eq!(
        (
            st_emp,
            b_emp["data"].as_array().map(Vec::len),
            &b_emp["data"][0]["id"],
            app.profile_lookup.call_count(),
        ),
        (StatusCode::OK, Some(1), &json!(fx.sch1), prof0)
    );
    Ok(())
}

async fn assert_internal_lessons_no_active_semester(
    app: &TestApp,
    pool: &PgPool,
    classroom_id: Uuid,
) -> TestResult {
    sqlx::query("UPDATE semesters SET is_active = false")
        .execute(pool)
        .await?;
    let employee_before = app.employee_lookup.call_count();
    let (st_no_sem, b_no_sem) = app
        .internal(
            Method::GET,
            &format!("/schedules/lessons?day=MONDAY&classroomId={classroom_id}"),
            None,
        )
        .await?;
    assert_eq!(
        (
            st_no_sem,
            &b_no_sem["data"],
            app.employee_lookup.call_count()
        ),
        (StatusCode::OK, &json!([]), employee_before)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schedules_internal_by_ids_and_lessons_xor_validation(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    let fx = seed_internal_fixture(&app, &pool).await?;
    assert_internal_auth_and_validation(&app, fx.c1, fx.emp1).await?;
    assert_internal_by_ids_zero_http(&app, &fx).await?;
    assert_internal_lessons(&app, &fx).await?;
    assert_internal_lessons_no_active_semester(&app, &pool, fx.c1).await
}
