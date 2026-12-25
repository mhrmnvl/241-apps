mod common;

use academic_service::seeds::reference_data;
use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::{Value, json};
use sqlx::PgPool;

const HOLIDAY_TYPES: [&str; 3] = [
    "Hari Libur Mingguan",
    "Hari Libur Nasional",
    "Hari Libur Sekolah",
];

async fn seed_calendar(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH year AS (
           INSERT INTO academic_years (name, start_year, is_active)
           VALUES ('2026/2027', 2026, true) RETURNING id),
         level AS (INSERT INTO grades (name, level) VALUES ('VII', 7) RETURNING id),
         class AS (
           INSERT INTO classrooms (academic_year_id, grade_id, code, capacity)
           SELECT year.id, level.id, 'VII-A', 30 FROM year, level RETURNING id),
         kinds AS (
           INSERT INTO academic_calendar_types (name, is_holiday)
           VALUES ('Libur', true), ('Kegiatan', false) RETURNING id, name),
         entries AS (
           INSERT INTO academic_calendars
             (academic_year_id, type_id, title, start_date, end_date, start_time, end_time, deleted_at)
           SELECT year.id, kinds.id, title, first::date, last::date, opens::time, closes::time,
                  CASE WHEN gone THEN now() END
           FROM year, (VALUES
             ('Libur', 'Libur Semester', '2026-12-21', '2027-01-02', NULL, NULL, false),
             ('Libur', 'Isra Mikraj', '2027-01-05', '2027-01-05', NULL, NULL, false),
             ('Libur', 'Pulang Cepat', '2026-12-10', '2026-12-10', '10:00', '12:00', false),
             ('Libur', 'Libur Kelas', '2026-12-11', '2026-12-11', NULL, NULL, false),
             ('Libur', 'Batal Libur', '2026-12-12', '2026-12-12', NULL, NULL, true),
             ('Kegiatan', 'Pekan Olahraga', '2026-12-14', '2026-12-15', NULL, NULL, false)
           ) AS entry (kind, title, first, last, opens, closes, gone)
           JOIN kinds ON kinds.name = entry.kind
           RETURNING id, title)
         INSERT INTO academic_calendar_classrooms (academic_calendar_id, classroom_id)
         SELECT entries.id, class.id FROM entries, class WHERE entries.title = 'Libur Kelas'",
    )
    .execute(pool)
    .await?;
    Ok(())
}

fn titles(body: &Value) -> Vec<&str> {
    let rows = body["data"].as_array().into_iter().flatten();
    rows.filter_map(|row| row["title"].as_str()).collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn holidays_are_whole_days_for_the_whole_school(pool: PgPool) -> TestResult {
    seed_calendar(&pool).await?;
    let app = TestApp::new(pool);
    let december = "/academic-calendars/holidays?fromDate=2026-12-01&toDate=2026-12-31";
    let (status, body) = app.internal(Method::GET, december, None).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(titles(&body), ["Libur Semester"]);
    assert_eq!(body["data"][0]["startDate"], "2026-12-21");
    assert_eq!(body["data"][0]["endDate"], "2027-01-02");

    let january = "/academic-calendars/holidays?fromDate=2027-01-02&toDate=2027-01-31";
    let (_, body) = app.internal(Method::GET, january, None).await?;
    assert_eq!(titles(&body), ["Libur Semester", "Isra Mikraj"]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn holidays_need_a_permission_and_a_short_range(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    app.identity.grant("nobody", &[]).await;
    let year = "/academic-calendars/holidays?fromDate=2026-01-01&toDate=2026-12-31";
    let (status, _) = app.bearer(Method::GET, year, "nobody", None).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    for (range, code) in [
        (
            "fromDate=2026-01-01&toDate=2028-01-02",
            "DATE_RANGE_TOO_LARGE",
        ),
        (
            "fromDate=2026-01-02&toDate=2026-01-01",
            "END_DATE_BEFORE_START",
        ),
        ("fromDate=kemarin&toDate=2026-01-01", "INVALID_REQUEST"),
    ] {
        let path = format!("/academic-calendars/holidays?{range}");
        let (status, body) = app.internal(Method::GET, &path, None).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{range}: {body}");
        assert_eq!(body["code"], code, "{range}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_calendar_type_keeps_its_holiday_mark(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    app.identity
        .grant(
            "admin",
            &[
                "academic-calendar-types.create",
                "academic-calendar-types.update",
            ],
        )
        .await;
    let path = "/academic-calendar-types";
    let plain = Some(json!({ "name": "Rapat" }));
    let (status, body) = app.bearer(Method::POST, path, "admin", plain).await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["isHoliday"], false);

    let marked = Some(json!({ "name": "Cuti Bersama", "isHoliday": true }));
    let (_, body) = app.bearer(Method::POST, path, "admin", marked).await?;
    assert_eq!(body["data"]["isHoliday"], true);
    let id = body["data"]["id"].as_str().ok_or("id")?;

    let one = format!("{path}/{id}");
    let renamed = Some(json!({ "name": "Cuti" }));
    let (_, body) = app.bearer(Method::PATCH, &one, "admin", renamed).await?;
    assert_eq!(body["data"]["isHoliday"], true);
    let cleared = Some(json!({ "isHoliday": false }));
    let (_, body) = app.bearer(Method::PATCH, &one, "admin", cleared).await?;
    assert_eq!(body["data"]["isHoliday"], false);
    Ok(())
}

#[sqlx::test(migrations = false)]
async fn the_migration_marks_the_three_holiday_types_that_exist(pool: PgPool) -> TestResult {
    let migrator = sqlx::migrate!("./migrations");
    migrator.run_to(2, &pool).await?;
    sqlx::query(
        "INSERT INTO academic_calendar_types (name)
         VALUES ('Hari Libur Nasional'), ('hari libur mingguan'), ('Hari Libur Sekolah'),
                ('Awal Semester'), ('Lainnya')",
    )
    .execute(&pool)
    .await?;
    migrator.run(&pool).await?;
    let marked: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM academic_calendar_types WHERE is_holiday ORDER BY lower(name)",
    )
    .fetch_all(&pool)
    .await?;
    let marked: Vec<String> = marked.iter().map(|name| name.to_lowercase()).collect();
    assert_eq!(marked, HOLIDAY_TYPES.map(str::to_lowercase));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_seed_marks_only_the_three_holiday_types(pool: PgPool) -> TestResult {
    sqlx::query(
        "WITH year AS (
           INSERT INTO academic_years (name, start_year, is_active)
           VALUES ('2026/2027', 2026, true) RETURNING id),
         kinds AS (
           INSERT INTO semester_types (code, name, sequence)
           VALUES ('ODD', 'Ganjil', 1), ('EVEN', 'Genap', 2)
           RETURNING id, sequence)
         INSERT INTO semesters (academic_year_id, type_id, is_active)
         SELECT year.id, kinds.id, sequence = 1 FROM year, kinds",
    )
    .execute(&pool)
    .await?;
    reference_data::run(&pool).await?;
    let marked: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM academic_calendar_types WHERE is_holiday ORDER BY name",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(marked, HOLIDAY_TYPES);
    Ok(())
}
