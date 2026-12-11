use std::collections::HashSet;
use std::time::Duration;

use academic_service::config::{
    AcademicConfig, DEFAULT_PORT, DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES,
    DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS, DEFAULT_ROLLOVER_REQUEST_TIMEOUT_SECS,
    DEFAULT_UPSTREAM_TIMEOUT_MS, clamp_rollover_timeout_secs,
};
use academic_service::shared::active_period::{
    resolve_active_academic_year_id, resolve_active_semester_id,
};
use academic_service::shared::classroom_display::classroom_display_name;
use academic_service::shared::day::Day;
use academic_service::shared::time_format::{format_hh_mm, parse_flexible_date, parse_hh_mm};
use chrono::{NaiveDate, NaiveTime};
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 41] = [
    "academic_settings",
    "academic_years",
    "semester_types",
    "semesters",
    "academic_calendar_types",
    "grades",
    "curricula",
    "grade_academic_years",
    "classrooms",
    "academic_calendars",
    "academic_calendar_classrooms",
    "classroom_supervisors",
    "classroom_structures",
    "subjects",
    "curriculum_subjects",
    "grade_subject_layouts",
    "time_slot_types",
    "time_slots",
    "teaching_assignments",
    "schedules",
    "extracurriculars",
    "extracurricular_schedules",
    "extracurricular_members",
    "student_achievements",
    "occupations",
    "educations",
    "income_ranges",
    "financing_sources",
    "disability_types",
    "special_needs",
    "student_residences",
    "parent_residences",
    "transportations",
    "travel_distances",
    "travel_times",
    "parent_life_statuses",
    "domiciles",
    "scholarship_categories",
    "scholarship_provider_types",
    "competition_fields",
    "competition_levels",
];

const EXPECTED_INCOME_RANGES: [(&str, &str, i32); 5] = [
    (
        "ad78a84c-a83f-4888-bdc6-7a9bf2f408d9",
        "Kurang dari Rp500.000",
        1,
    ),
    (
        "ffc9086f-7df5-40ff-8045-95d194c50e5b",
        "Rp500.000–Rp1.000.000",
        2,
    ),
    (
        "861993f5-7504-46e8-b888-359c65a4fc6f",
        "Rp1.000.000–Rp2.000.000",
        3,
    ),
    (
        "3f2b33e9-269f-4302-9b19-896f634512ce",
        "Rp2.000.000–Rp3.000.000",
        4,
    ),
    (
        "53f22a40-5c05-41a3-a083-0ccf4bd4a194",
        "Lebih dari Rp3.000.000",
        5,
    ),
];

const EXPECTED_SIMPLE_LIST_COUNTS: [(&str, i64); 17] = [
    ("occupations", 13),
    ("educations", 10),
    ("income_ranges", 5),
    ("financing_sources", 5),
    ("disability_types", 9),
    ("special_needs", 5),
    ("student_residences", 7),
    ("parent_residences", 6),
    ("transportations", 8),
    ("travel_distances", 5),
    ("travel_times", 5),
    ("parent_life_statuses", 3),
    ("domiciles", 2),
    ("scholarship_categories", 5),
    ("scholarship_provider_types", 6),
    ("competition_fields", 5),
    ("competition_levels", 6),
];

#[sqlx::test(migrations = "./migrations")]
async fn migration_creates_41_tables_singleton_and_income_range_uuids(pool: PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public' AND table_name <> '_sqlx_migrations'",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(tables.len(), 41);
    let table_set: HashSet<&str> = tables.iter().map(String::as_str).collect();
    for expected in EXPECTED_TABLES {
        assert!(table_set.contains(expected), "missing table {expected}");
    }

    let (score, holidays): (i32, Vec<i32>) = sqlx::query_as(
        "SELECT default_passing_score, weekly_holidays FROM academic_settings WHERE singleton = true",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(score, 75);
    assert_eq!(holidays, vec![0]);

    for (raw_id, expected_name, expected_order) in EXPECTED_INCOME_RANGES {
        let id = Uuid::parse_str(raw_id)?;
        let (name, sort_order): (String, i32) =
            sqlx::query_as("SELECT name, sort_order FROM income_ranges WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(name, expected_name);
        assert_eq!(sort_order, expected_order);
    }

    let kip_order: i32 =
        sqlx::query_scalar("SELECT sort_order FROM scholarship_categories WHERE name = 'KIP/PIP'")
            .fetch_one(&pool)
            .await?;
    assert_eq!(kip_order, 0);

    for (table, expected_count) in EXPECTED_SIMPLE_LIST_COUNTS {
        let sql = format!("SELECT count(*) FROM {table} WHERE deleted_at IS NULL");
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&pool)
            .await?;
        assert_eq!(
            count, expected_count,
            "unexpected baseline count for {table}"
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn migration_enforces_active_period_and_soft_delete_partial_uniques(
    pool: PgPool,
) -> TestResult {
    let first_year: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2025/2026', 2025, true) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    let second_active = sqlx::query(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2026/2027', 2026, true)",
    )
    .execute(&pool)
    .await;
    assert!(second_active.is_err());

    sqlx::query("UPDATE academic_years SET deleted_at = now() WHERE id = $1")
        .bind(first_year)
        .execute(&pool)
        .await?;

    let recreated_year: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2025/2026', 2025, true) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    assert_ne!(first_year, recreated_year);

    let dup_occ = sqlx::query("INSERT INTO occupations (name) VALUES ('pns')")
        .execute(&pool)
        .await;
    assert!(dup_occ.is_err());

    let sem_type: Uuid = sqlx::query_scalar(
        "INSERT INTO semester_types (name, sequence) VALUES ('Ganjil', 1) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let bad_dates = sqlx::query(
        "INSERT INTO semesters (academic_year_id, type_id, start_date, end_date) VALUES ($1, $2, '2026-07-15', '2026-07-15')",
    )
    .bind(recreated_year)
    .bind(sem_type)
    .execute(&pool)
    .await;
    assert!(bad_dates.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn migration_enforces_curricula_classrooms_and_day_checks(pool: PgPool) -> TestResult {
    let y1: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year) VALUES ('2025/2026', 2025) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let y2: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year) VALUES ('2026/2027', 2026) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    sqlx::query("INSERT INTO curricula (academic_year_id, name) VALUES ($1, 'Merdeka')")
        .bind(y1)
        .execute(&pool)
        .await?;
    let dup_case =
        sqlx::query("INSERT INTO curricula (academic_year_id, name) VALUES ($1, 'merdeka')")
            .bind(y1)
            .execute(&pool)
            .await;
    assert!(dup_case.is_err());
    sqlx::query("INSERT INTO curricula (academic_year_id, name) VALUES ($1, 'Merdeka')")
        .bind(y2)
        .execute(&pool)
        .await?;

    let grade: Uuid =
        sqlx::query_scalar("INSERT INTO grades (level, name) VALUES (7, 'VII') RETURNING id")
            .fetch_one(&pool)
            .await?;
    sqlx::query(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, capacity) VALUES ($1, $2, 'VII-A', 32)",
    )
    .bind(y1)
    .bind(grade)
    .execute(&pool)
    .await?;
    let dup_class = sqlx::query(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, capacity) VALUES ($1, $2, 'VII-A', 30)",
    )
    .bind(y1)
    .bind(grade)
    .execute(&pool)
    .await;
    assert!(dup_class.is_err());

    let bad_days = sqlx::query(
        "INSERT INTO time_slot_types (code, name, days) VALUES ('BAD', 'Bad', ARRAY['SUNDAY']::VARCHAR(16)[])",
    )
    .execute(&pool)
    .await;
    assert!(bad_days.is_err());

    let dup_singleton = sqlx::query("INSERT INTO academic_settings (singleton) VALUES (false)")
        .execute(&pool)
        .await;
    assert!(dup_singleton.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn active_period_resolves_none_and_active_ids(pool: PgPool) -> TestResult {
    assert_eq!(resolve_active_academic_year_id(&pool).await?, None);
    assert_eq!(resolve_active_semester_id(&pool).await?, None);

    sqlx::query(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2024/2025', 2024, false)",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO academic_years (name, start_year, is_active, deleted_at) VALUES ('2023/2024', 2023, true, now())",
    )
    .execute(&pool)
    .await?;
    assert_eq!(resolve_active_academic_year_id(&pool).await?, None);

    let active_year: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2025/2026', 2025, true) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        resolve_active_academic_year_id(&pool).await?,
        Some(active_year)
    );

    let sem_type: Uuid = sqlx::query_scalar(
        "INSERT INTO semester_types (name, sequence) VALUES ('Ganjil', 1) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let active_sem: Uuid = sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active) VALUES ($1, $2, true) RETURNING id",
    )
    .bind(active_year)
    .bind(sem_type)
    .fetch_one(&pool)
    .await?;
    assert_eq!(resolve_active_semester_id(&pool).await?, Some(active_sem));
    Ok(())
}

#[test]
fn parse_hh_mm_and_format_hh_mm_enforce_strict_format() -> TestResult {
    let midnight = parse_hh_mm("00:00")?;
    assert_eq!(
        midnight,
        NaiveTime::from_hms_opt(0, 0, 0).ok_or("bad time")?
    );
    assert_eq!(format_hh_mm(midnight), "00:00");

    let last_minute = parse_hh_mm("23:59")?;
    assert_eq!(
        last_minute,
        NaiveTime::from_hms_opt(23, 59, 0).ok_or("bad time")?
    );
    assert_eq!(format_hh_mm(last_minute), "23:59");

    for invalid in [
        "24:00",
        "23:60",
        "7:00",
        "07:5",
        "07:00:00",
        "1970-01-01T07:00:00.000Z",
        " 07:00",
        "",
    ] {
        assert!(
            parse_hh_mm(invalid).is_err(),
            "expected error for {invalid}"
        );
    }
    Ok(())
}

#[test]
fn parse_flexible_date_accepts_date_and_rfc3339_and_rejects_invalid() -> TestResult {
    let expected = NaiveDate::from_ymd_opt(2026, 7, 15).ok_or("bad date")?;
    assert_eq!(parse_flexible_date("2026-07-15")?, expected);
    assert_eq!(parse_flexible_date("2026-07-15T00:00:00.000Z")?, expected);
    assert_eq!(parse_flexible_date("2026-07-15T07:30:00+07:00")?, expected);

    for invalid in [
        "invalid",
        "2026-02-30",
        "2026-7-5",
        "2026-07-15Tgarbage",
        "",
    ] {
        assert!(
            parse_flexible_date(invalid).is_err(),
            "expected error for {invalid}"
        );
    }
    Ok(())
}

#[test]
fn classroom_display_name_formats_combinations() {
    assert_eq!(
        classroom_display_name(Some("VII-A"), Some("Abu Bakar"), Some("Kelas 7")),
        "VII-A (Abu Bakar)"
    );
    assert_eq!(
        classroom_display_name(Some("VII-A"), None, Some("VII")),
        "VII-A"
    );
    assert_eq!(
        classroom_display_name(None, Some("A"), Some("VII")),
        "VII A"
    );
    assert_eq!(classroom_display_name(Some(""), None, Some("VII")), "VII");
    assert_eq!(
        classroom_display_name(None, Some("Abu Bakar"), None),
        "Abu Bakar"
    );
    assert_eq!(
        classroom_display_name(Some("  "), Some("  "), Some("  ")),
        ""
    );
    assert_eq!(classroom_display_name(None, None, None), "");
}

#[test]
fn day_round_trip_order_and_indonesian_labels() -> TestResult {
    let expected = [
        (Day::Monday, "MONDAY", 1i16, "Senin"),
        (Day::Tuesday, "TUESDAY", 2, "Selasa"),
        (Day::Wednesday, "WEDNESDAY", 3, "Rabu"),
        (Day::Thursday, "THURSDAY", 4, "Kamis"),
        (Day::Friday, "FRIDAY", 5, "Jumat"),
        (Day::Saturday, "SATURDAY", 6, "Sabtu"),
    ];
    for (day, raw, order, label) in expected {
        assert_eq!(day.as_str(), raw);
        assert_eq!(Day::from_db(raw)?, day);
        assert_eq!(day.day_order(), order);
        assert_eq!(day.indonesian_label(), label);
        let serialized = serde_json::to_string(&day)?;
        assert_eq!(serialized, format!("\"{raw}\""));
        let deserialized: Day = serde_json::from_str(&serialized)?;
        assert_eq!(deserialized, day);
    }
    assert!(Day::from_db("SUNDAY").is_err());
    assert!(Day::from_db("monday").is_err());
    Ok(())
}

#[test]
fn academic_config_defaults_and_rollover_clamping() {
    assert_eq!(DEFAULT_PORT, 3200);
    assert_eq!(DEFAULT_PROFILE_LOOKUP_CACHE_TTL_MS, 60_000);
    assert_eq!(DEFAULT_PROFILE_LOOKUP_CACHE_MAX_ENTRIES, 2_000);
    assert_eq!(DEFAULT_UPSTREAM_TIMEOUT_MS, 10_000);
    assert_eq!(DEFAULT_ROLLOVER_REQUEST_TIMEOUT_SECS, 60);
    assert_eq!(clamp_rollover_timeout_secs(0), Duration::from_secs(15));
    assert_eq!(clamp_rollover_timeout_secs(14), Duration::from_secs(15));
    assert_eq!(clamp_rollover_timeout_secs(15), Duration::from_secs(15));
    assert_eq!(clamp_rollover_timeout_secs(60), Duration::from_secs(60));
    assert_eq!(clamp_rollover_timeout_secs(300), Duration::from_secs(300));
    assert_eq!(clamp_rollover_timeout_secs(999), Duration::from_secs(300));
    assert!(AcademicConfig::from_env().is_err());
}
