mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn grant_perms(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity
        .grant("read", &["academic-calendars.read"])
        .await;
    app.identity
        .grant(
            "admin",
            &[
                "academic-calendars.read",
                "academic-calendars.create",
                "academic-calendars.update",
                "academic-calendars.delete",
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

async fn insert_calendar_type(pool: &PgPool, name: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO academic_calendar_types (name) VALUES ($1) RETURNING id")
        .bind(name)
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
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity)
         VALUES ($1, $2, $3, $4, 30) RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .bind(name)
    .fetch_one(pool)
    .await
}

fn parse_uuid(val: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = val.as_str().ok_or("expected uuid string")?;
    Ok(Uuid::parse_str(raw)?)
}

struct CalendarFixture {
    y_active: Uuid,
    y_past: Uuid,
    sem_active: Uuid,
    sem_past: Uuid,
    type_exam: Uuid,
    type_holiday: Uuid,
    cls_a: Uuid,
    cls_b: Uuid,
    cls_deleted: Uuid,
}

async fn seed_fixture(pool: &PgPool) -> Result<CalendarFixture, sqlx::Error> {
    let y_active = insert_year(pool, "2025/2026", 2025, true).await?;
    let y_past = insert_year(pool, "2024/2025", 2024, false).await?;
    let sem_active = insert_semester(pool, y_active, "Ganjil", 1, true).await?;
    let sem_past = insert_semester(pool, y_past, "Ganjil Lama", 1, false).await?;
    let type_exam = insert_calendar_type(pool, "Ujian").await?;
    let type_holiday = insert_calendar_type(pool, "Libur").await?;
    let g7 = insert_grade(pool, 7, "Kelas VII").await?;
    let cls_a = insert_classroom(pool, y_active, g7, "VII-A", Some("7A")).await?;
    let cls_b = insert_classroom(pool, y_active, g7, "VII-B", None).await?;
    let cls_deleted = insert_classroom(pool, y_active, g7, "VII-Z", Some("Deleted")).await?;
    sqlx::query("UPDATE classrooms SET deleted_at = now() WHERE id = $1")
        .bind(cls_deleted)
        .execute(pool)
        .await?;
    Ok(CalendarFixture {
        y_active,
        y_past,
        sem_active,
        sem_past,
        type_exam,
        type_holiday,
        cls_a,
        cls_b,
        cls_deleted,
    })
}

async fn assert_authz(app: &TestApp, fx: &CalendarFixture) -> TestResult {
    let (st_unauth, _) = send_json(
        &app.router,
        Method::GET,
        "/academic-calendars",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);
    let (st_no_read, _) = app
        .bearer(Method::GET, "/academic-calendars", "none", None)
        .await?;
    assert_eq!(st_no_read, StatusCode::FORBIDDEN);
    let (st_no_create, _) = app
        .bearer(
            Method::POST,
            "/academic-calendars",
            "read",
            Some(json!({
                "academicYearId": fx.y_active,
                "title": "UTS",
                "typeId": fx.type_exam,
                "startDate": "2025-10-01",
                "endDate": "2025-10-05"
            })),
        )
        .await?;
    assert_eq!(st_no_create, StatusCode::FORBIDDEN);
    let (st_no_bulk, _) = app
        .bearer(
            Method::DELETE,
            "/academic-calendars/bulk",
            "read",
            Some(json!({ "ids": [Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(st_no_bulk, StatusCode::FORBIDDEN);
    assert_item_authz(app).await
}

async fn assert_item_authz(app: &TestApp) -> TestResult {
    let item_uri = format!("/academic-calendars/{}", Uuid::new_v4());
    let (st_get, _) = app.bearer(Method::GET, &item_uri, "none", None).await?;
    let (st_patch, _) = app
        .bearer(
            Method::PATCH,
            &item_uri,
            "read",
            Some(json!({ "title": "Denied" })),
        )
        .await?;
    let (st_del, _) = app.bearer(Method::DELETE, &item_uri, "read", None).await?;
    assert_eq!(
        (st_get, st_patch, st_del),
        (
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN
        )
    );
    Ok(())
}

async fn assert_create_bad_inputs(app: &TestApp, fx: &CalendarFixture) -> TestResult {
    let bad_payloads = [
        json!({ "academicYearId": fx.y_active, "title": "   ", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-02" }),
        json!({ "academicYearId": fx.y_active, "title": "A".repeat(201), "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-02" }),
        json!({ "academicYearId": fx.y_active, "title": "Bad Date", "typeId": fx.type_exam, "startDate": "2025-10-05", "endDate": "2025-10-01" }),
        json!({ "academicYearId": fx.y_active, "title": "Half Pair 1", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-01", "startTime": "08:00" }),
        json!({ "academicYearId": fx.y_active, "title": "Half Pair 2", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-01", "endTime": "12:00" }),
        json!({ "academicYearId": fx.y_active, "title": "ISO Time", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-01", "startTime": "1970-01-01T08:00:00.000Z", "endTime": "12:00" }),
        json!({ "academicYearId": fx.y_active, "title": "Equal Time", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-01", "startTime": "09:00", "endTime": "09:00" }),
        json!({ "academicYearId": fx.y_active, "title": "Backwards Time", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-01", "startTime": "11:00", "endTime": "09:00" }),
        json!({ "academicYearId": fx.y_active, "semesterId": fx.sem_past, "title": "Wrong Year Sem", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-02" }),
    ];
    for payload in bad_payloads {
        let (st, _) = app
            .bearer(Method::POST, "/academic-calendars", "admin", Some(payload))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    let missing_fk_payloads = [
        json!({ "academicYearId": Uuid::new_v4(), "title": "No Year", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-02" }),
        json!({ "academicYearId": fx.y_active, "title": "No Type", "typeId": Uuid::new_v4(), "startDate": "2025-10-01", "endDate": "2025-10-02" }),
        json!({ "academicYearId": fx.y_active, "semesterId": Uuid::new_v4(), "title": "No Sem", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-02" }),
        json!({ "academicYearId": fx.y_active, "title": "No Cls", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-02", "classroomIds": [fx.cls_a, Uuid::new_v4()] }),
        json!({ "academicYearId": fx.y_active, "title": "Del Cls", "typeId": fx.type_exam, "startDate": "2025-10-01", "endDate": "2025-10-02", "classroomIds": [fx.cls_deleted] }),
    ];
    for payload in missing_fk_payloads {
        let (st, _) = app
            .bearer(Method::POST, "/academic-calendars", "admin", Some(payload))
            .await?;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }
    Ok(())
}

fn assert_exam_calendar_fields(data: &Value, fx: &CalendarFixture) {
    assert_eq!(data["title"], json!("UTS Ganjil"));
    assert_eq!(data["startDate"], json!("2025-10-01"));
    assert_eq!(data["endDate"], json!("2025-10-01"));
    assert_eq!(data["startTime"], json!("07:30"));
    assert_eq!(data["endTime"], json!("10:15"));
    assert_eq!(data["description"], json!("Ujian Tengah Semester"));
    assert_eq!(data["academicYear"]["name"], json!("2025/2026"));
    assert_eq!(data["semester"]["type"]["name"], json!("Ganjil"));
    assert_eq!(data["type"]["name"], json!("Ujian"));
    assert_eq!(
        data["classrooms"],
        json!([
            { "id": fx.cls_a, "code": "VII-A", "name": "7A" },
            { "id": fx.cls_b, "code": "VII-B", "name": null }
        ])
    );
}

async fn assert_create_detail(
    app: &TestApp,
    fx: &CalendarFixture,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let payload = json!({
        "academicYearId": fx.y_active,
        "semesterId": fx.sem_active,
        "title": "  UTS Ganjil  ",
        "typeId": fx.type_exam,
        "startDate": "2025-10-01T00:00:00Z",
        "endDate": "2025-10-01",
        "startTime": "07:30",
        "endTime": "10:15",
        "description": "  Ujian Tengah Semester  ",
        "classroomIds": [fx.cls_b, fx.cls_a, fx.cls_b]
    });
    let (st, body) = app
        .bearer(Method::POST, "/academic-calendars", "admin", Some(payload))
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_exam_calendar_fields(&body["data"], fx);
    parse_uuid(&body["data"]["id"])
}

async fn assert_get_by_id(app: &TestApp, cal_id: Uuid) -> TestResult {
    let (st_get, b_get) = app
        .bearer(
            Method::GET,
            &format!("/academic-calendars/{cal_id}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(b_get["data"]["id"], json!(cal_id));
    let (st_missing, _) = app
        .bearer(
            Method::GET,
            &format!("/academic-calendars/{}", Uuid::new_v4()),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);
    Ok(())
}

async fn create_holiday_calendar(
    app: &TestApp,
    fx: &CalendarFixture,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = app
        .bearer(
            Method::POST,
            "/academic-calendars",
            "admin",
            Some(json!({
                "academicYearId": fx.y_past,
                "title": "Libur Awal",
                "typeId": fx.type_holiday,
                "startDate": "2024-08-17",
                "endDate": "2024-08-17",
                "description": "   "
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(
        (
            &body["data"]["description"],
            &body["data"]["semester"],
            &body["data"]["startTime"],
            &body["data"]["classrooms"],
        ),
        (&Value::Null, &Value::Null, &Value::Null, &json!([]))
    );
    parse_uuid(&body["data"]["id"])
}

async fn assert_list_filters(
    app: &TestApp,
    fx: &CalendarFixture,
    cal_holiday: Uuid,
    cal_exam: Uuid,
) -> TestResult {
    let (st_all, b_all) = app
        .bearer(Method::GET, "/academic-calendars", "read", None)
        .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(b_all["meta"], json!({ "total": 2, "page": 1, "limit": 20 }));
    assert_eq!(
        (&b_all["data"][0]["id"], &b_all["data"][1]["id"]),
        (&json!(cal_holiday), &json!(cal_exam))
    );
    let checks = [
        (
            format!("/academic-calendars?academicYearId={}", fx.y_active),
            cal_exam,
        ),
        (
            format!("/academic-calendars?semesterId={}", fx.sem_active),
            cal_exam,
        ),
        (
            format!("/academic-calendars?typeId={}", fx.type_holiday),
            cal_holiday,
        ),
    ];
    for (uri, expected_id) in checks {
        let (st, body) = app.bearer(Method::GET, &uri, "read", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["meta"]["total"], json!(1));
        assert_eq!(body["data"][0]["id"], json!(expected_id));
    }
    Ok(())
}

async fn assert_pagination_and_soft_deleted_classroom(
    app: &TestApp,
    pool: &PgPool,
    fx: &CalendarFixture,
    cal_exam: Uuid,
) -> TestResult {
    let (st_p2, b_p2) = app
        .bearer(
            Method::GET,
            "/academic-calendars?page=2&limit=1",
            "read",
            None,
        )
        .await?;
    assert_eq!(st_p2, StatusCode::OK);
    assert_eq!(b_p2["meta"], json!({ "total": 2, "page": 2, "limit": 1 }));
    assert_eq!(b_p2["data"][0]["id"], json!(cal_exam));

    let (st_cap, b_cap) = app
        .bearer(Method::GET, "/academic-calendars?limit=500", "read", None)
        .await?;
    assert_eq!(st_cap, StatusCode::OK);
    assert_eq!(b_cap["meta"]["limit"], json!(100));

    sqlx::query("UPDATE classrooms SET deleted_at = now() WHERE id = $1")
        .bind(fx.cls_b)
        .execute(pool)
        .await?;
    let (st_after, b_after) = app
        .bearer(
            Method::GET,
            &format!("/academic-calendars/{cal_exam}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_after, StatusCode::OK);
    assert_eq!(
        b_after["data"]["classrooms"],
        json!([{ "id": fx.cls_a, "code": "VII-A", "name": "7A" }])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn calendars_crud_hh_mm_classrooms_and_validation(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_perms(&app).await;
    let fx = seed_fixture(&pool).await?;
    assert_authz(&app, &fx).await?;
    assert_create_bad_inputs(&app, &fx).await?;
    let cal_exam = assert_create_detail(&app, &fx).await?;
    assert_get_by_id(&app, cal_exam).await?;
    let cal_holiday = create_holiday_calendar(&app, &fx).await?;
    assert_list_filters(&app, &fx, cal_holiday, cal_exam).await?;
    assert_pagination_and_soft_deleted_classroom(&app, &pool, &fx, cal_exam).await
}

async fn create_base_calendar(
    app: &TestApp,
    fx: &CalendarFixture,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = app
        .bearer(
            Method::POST,
            "/academic-calendars",
            "admin",
            Some(json!({
                "academicYearId": fx.y_active,
                "semesterId": fx.sem_active,
                "title": "Rapat Guru",
                "typeId": fx.type_exam,
                "startDate": "2025-09-10",
                "endDate": "2025-09-12",
                "startTime": "08:00",
                "endTime": "12:00",
                "description": "Ruang aula",
                "classroomIds": [fx.cls_a]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    parse_uuid(&body["data"]["id"])
}

async fn assert_patch_time_merges(app: &TestApp, uri: &str) -> TestResult {
    for bad in [
        json!({ "startTime": "12:00" }),
        json!({ "startTime": "13:00" }),
        json!({ "startTime": null }),
        json!({ "endDate": "2025-09-09" }),
        json!({ "startDate": "2025-09-13" }),
    ] {
        let (st, _) = app.bearer(Method::PATCH, uri, "admin", Some(bad)).await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    let (st_ok, b_ok) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "startTime": "09:30" })),
        )
        .await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(
        (&b_ok["data"]["startTime"], &b_ok["data"]["endTime"]),
        (&json!("09:30"), &json!("12:00"))
    );
    Ok(())
}

async fn assert_patch_clear_and_reset_times(app: &TestApp, uri: &str) -> TestResult {
    let (st_clr, b_clr) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "startTime": null, "endTime": null })),
        )
        .await?;
    assert_eq!(st_clr, StatusCode::OK);
    assert_eq!(
        (&b_clr["data"]["startTime"], &b_clr["data"]["endTime"]),
        (&Value::Null, &Value::Null)
    );
    let (st_half, _) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "endTime": "11:00" })),
        )
        .await?;
    assert_eq!(st_half, StatusCode::BAD_REQUEST);
    let (st_set, b_set) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "startTime": "08:00", "endTime": "11:00", "description": "   " })),
        )
        .await?;
    assert_eq!(st_set, StatusCode::OK);
    assert_eq!(
        (
            &b_set["data"]["startTime"],
            &b_set["data"]["endTime"],
            &b_set["data"]["description"],
        ),
        (&json!("08:00"), &json!("11:00"), &Value::Null)
    );
    Ok(())
}

async fn assert_patch_fk_guards(app: &TestApp, fx: &CalendarFixture, uri: &str) -> TestResult {
    for mismatch in [
        json!({ "semesterId": fx.sem_past }),
        json!({ "academicYearId": fx.y_past }),
    ] {
        let (st, _) = app
            .bearer(Method::PATCH, uri, "admin", Some(mismatch))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    for missing in [
        json!({ "academicYearId": Uuid::new_v4() }),
        json!({ "typeId": Uuid::new_v4() }),
        json!({ "semesterId": Uuid::new_v4() }),
        json!({ "classroomIds": [Uuid::new_v4()] }),
    ] {
        let (st, _) = app
            .bearer(Method::PATCH, uri, "admin", Some(missing))
            .await?;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }
    Ok(())
}

async fn assert_patch_classrooms_replace(
    app: &TestApp,
    fx: &CalendarFixture,
    uri: &str,
) -> TestResult {
    let (st_keep, b_keep) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "title": "Rapat Bulanan" })),
        )
        .await?;
    assert_eq!(st_keep, StatusCode::OK);
    assert_eq!(
        b_keep["data"]["classrooms"].as_array().map(Vec::len),
        Some(1)
    );
    let (st_rep, b_rep) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "classroomIds": [fx.cls_b, fx.cls_b] })),
        )
        .await?;
    assert_eq!(st_rep, StatusCode::OK);
    assert_eq!(
        b_rep["data"]["classrooms"],
        json!([{ "id": fx.cls_b, "code": "VII-B", "name": null }])
    );
    Ok(())
}

async fn assert_patch_clear_classrooms_and_nullables(
    app: &TestApp,
    fx: &CalendarFixture,
    uri: &str,
) -> TestResult {
    let (st_null_cls, b_null_cls) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "classroomIds": null })),
        )
        .await?;
    assert_eq!(st_null_cls, StatusCode::OK);
    assert_eq!(b_null_cls["data"]["classrooms"], json!([]));
    let (st_reattach, _) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "classroomIds": [fx.cls_a] })),
        )
        .await?;
    assert_eq!(st_reattach, StatusCode::OK);
    let (st_clear, b_clear) = app
        .bearer(
            Method::PATCH,
            uri,
            "admin",
            Some(json!({ "classroomIds": [], "semesterId": null, "description": null })),
        )
        .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert_eq!(
        (
            &b_clear["data"]["classrooms"],
            &b_clear["data"]["semesterId"],
            &b_clear["data"]["semester"],
            &b_clear["data"]["description"],
        ),
        (&json!([]), &Value::Null, &Value::Null, &Value::Null)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn calendars_patch_merges_hours_and_clears_nullable_fields(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_perms(&app).await;
    let fx = seed_fixture(&pool).await?;
    let cal_id = create_base_calendar(&app, &fx).await?;
    let uri = format!("/academic-calendars/{cal_id}");
    assert_patch_time_merges(&app, &uri).await?;
    assert_patch_clear_and_reset_times(&app, &uri).await?;
    assert_patch_fk_guards(&app, &fx, &uri).await?;
    assert_patch_classrooms_replace(&app, &fx, &uri).await?;
    assert_patch_clear_classrooms_and_nullables(&app, &fx, &uri).await
}

async fn create_simple_calendar(
    app: &TestApp,
    fx: &CalendarFixture,
    title: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = app
        .bearer(
            Method::POST,
            "/academic-calendars",
            "admin",
            Some(json!({
                "academicYearId": fx.y_active,
                "title": title,
                "typeId": fx.type_holiday,
                "startDate": "2025-11-01",
                "endDate": "2025-11-02"
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    parse_uuid(&body["data"]["id"])
}

async fn assert_bulk_delete_guards(app: &TestApp, id1: Uuid) -> TestResult {
    let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    for bad in [json!({ "ids": [] }), json!({ "ids": too_many })] {
        let (st, _) = app
            .bearer(
                Method::DELETE,
                "/academic-calendars/bulk",
                "admin",
                Some(bad),
            )
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    let (st_partial, _) = app
        .bearer(
            Method::DELETE,
            "/academic-calendars/bulk",
            "admin",
            Some(json!({ "ids": [id1, Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(st_partial, StatusCode::NOT_FOUND);
    let (st_alive, _) = app
        .bearer(
            Method::GET,
            &format!("/academic-calendars/{id1}"),
            "read",
            None,
        )
        .await?;
    assert_eq!(st_alive, StatusCode::OK);
    Ok(())
}

async fn assert_bulk_delete_pair(app: &TestApp, id1: Uuid, id2: Uuid) -> TestResult {
    let (st_ok, _) = app
        .bearer(
            Method::DELETE,
            "/academic-calendars/bulk",
            "admin",
            Some(json!({ "ids": [id1, id2, id1] })),
        )
        .await?;
    assert_eq!(st_ok, StatusCode::NO_CONTENT);
    for gone in [id1, id2] {
        let (st, _) = app
            .bearer(
                Method::GET,
                &format!("/academic-calendars/{gone}"),
                "read",
                None,
            )
            .await?;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }
    Ok(())
}

async fn assert_mixed_deleted_and_single_delete(
    app: &TestApp,
    deleted_id: Uuid,
    id2: Uuid,
    live_id: Uuid,
) -> TestResult {
    let (st_mixed, _) = app
        .bearer(
            Method::DELETE,
            "/academic-calendars/bulk",
            "admin",
            Some(json!({ "ids": [live_id, deleted_id] })),
        )
        .await?;
    assert_eq!(st_mixed, StatusCode::NOT_FOUND);
    let uri3 = format!("/academic-calendars/{live_id}");
    let (st_alive, _) = app.bearer(Method::GET, &uri3, "read", None).await?;
    let (st_one, _) = app.bearer(Method::DELETE, &uri3, "admin", None).await?;
    let (st_again, _) = app.bearer(Method::DELETE, &uri3, "admin", None).await?;
    let (st_bulk_again, _) = app
        .bearer(
            Method::DELETE,
            "/academic-calendars/bulk",
            "admin",
            Some(json!({ "ids": [deleted_id, id2] })),
        )
        .await?;
    let (st_list, b_list) = app
        .bearer(Method::GET, "/academic-calendars", "read", None)
        .await?;
    assert_eq!(
        (st_alive, st_one, st_again, st_bulk_again, st_list),
        (
            StatusCode::OK,
            StatusCode::NO_CONTENT,
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
            StatusCode::OK
        )
    );
    assert_eq!(b_list["meta"]["total"], json!(0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn calendars_bulk_delete_is_atomic(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_perms(&app).await;
    let fx = seed_fixture(&pool).await?;
    let id1 = create_simple_calendar(&app, &fx, "Event 1").await?;
    let id2 = create_simple_calendar(&app, &fx, "Event 2").await?;
    let id3 = create_simple_calendar(&app, &fx, "Event 3").await?;
    assert_bulk_delete_guards(&app, id1).await?;
    assert_bulk_delete_pair(&app, id1, id2).await?;
    assert_mixed_deleted_and_single_delete(&app, id1, id2, id3).await
}

#[test]
fn calendars_openapi_registers_all_six_operations() {
    let mut doc = utoipa::openapi::OpenApi::default();
    academic_service::modules::merge_openapi(&mut doc);
    let root = doc.paths.paths.get("/academic-calendars");
    assert!(root.is_some_and(|item| item.get.is_some() && item.post.is_some()));
    let by_id = doc.paths.paths.get("/academic-calendars/{id}");
    assert!(
        by_id.is_some_and(|item| item.get.is_some()
            && item.patch.is_some()
            && item.delete.is_some())
    );
    let bulk = doc.paths.paths.get("/academic-calendars/bulk");
    assert!(bulk.is_some_and(|item| item.delete.is_some()));
}
