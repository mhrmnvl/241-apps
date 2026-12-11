use std::collections::{HashMap, HashSet};
use std::time::Duration;

use platform_core::config::ConfigError;
use platform_core::time::jakarta_tz;
use sqlx::PgPool;
use sqlx::postgres::PgQueryResult;
use student_service::config::StudentConfig;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 7] = [
    "students",
    "student_participant_numbers",
    "parents",
    "student_parents",
    "student_enrollments",
    "student_graduations",
    "student_graduation_holds",
];

fn assert_pg_code(result: Result<PgQueryResult, sqlx::Error>, expected: &str) -> TestResult {
    match result {
        Err(err) => {
            let code = err
                .as_database_error()
                .and_then(sqlx::error::DatabaseError::code);
            assert_eq!(code.as_deref(), Some(expected));
            Ok(())
        }
        Ok(_) => Err(format!("expected PostgreSQL error code {expected}").into()),
    }
}

fn base_env() -> HashMap<&'static str, String> {
    HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://mts241:mts241@127.0.0.1:5433/student".to_owned(),
        ),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:3000".to_owned()),
        ("ACADEMIC_SERVICE_URL", "http://127.0.0.1:3200".to_owned()),
        ("ASSESSMENT_SERVICE_URL", "http://127.0.0.1:4000".to_owned()),
        (
            "PROVISIONING_SERVICE_TOKEN",
            "local-provisioning-token".to_owned(),
        ),
    ])
}

async fn insert_student(pool: &PgPool, nis: &str, nisn: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO students (user_id, nis, nisn) VALUES ($1, $2, $3) RETURNING id")
        .bind(Uuid::new_v4())
        .bind(nis)
        .bind(nisn)
        .fetch_one(pool)
        .await
}

async fn insert_parent(pool: &PgPool, nik: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO parents (name, nik, birth_place, birth_date, occupation_id) \
         VALUES ('Budi', $1, 'Bandung', '1980-05-10', $2) RETURNING id",
    )
    .bind(nik)
    .bind(Uuid::new_v4())
    .fetch_one(pool)
    .await
}

async fn assert_all_tables_present(pool: &PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(pool)
    .await?;
    let table_set: HashSet<&str> = tables.iter().map(String::as_str).collect();
    for expected in EXPECTED_TABLES {
        assert!(table_set.contains(expected), "missing table {expected}");
    }
    Ok(())
}

async fn assert_student_checks(pool: &PgPool) -> TestResult {
    let bad_status = sqlx::query("INSERT INTO students (user_id, status) VALUES ($1, 'UNKNOWN')")
        .bind(Uuid::new_v4())
        .execute(pool)
        .await;
    assert_pg_code(bad_status, "23514")?;

    let bad_family =
        sqlx::query("INSERT INTO students (user_id, family_status) VALUES ($1, 'FOSTER')")
            .bind(Uuid::new_v4())
            .execute(pool)
            .await;
    assert_pg_code(bad_family, "23514")?;

    let bad_child_order = sqlx::query("INSERT INTO students (user_id, child_order) VALUES ($1, 0)")
        .bind(Uuid::new_v4())
        .execute(pool)
        .await;
    assert_pg_code(bad_child_order, "23514")?;

    let bad_siblings = sqlx::query("INSERT INTO students (user_id, sibling_count) VALUES ($1, -1)")
        .bind(Uuid::new_v4())
        .execute(pool)
        .await;
    assert_pg_code(bad_siblings, "23514")
}

async fn assert_parent_and_enrollment_checks(
    pool: &PgPool,
    student_id: Uuid,
    parent_id: Uuid,
) -> TestResult {
    let bad_income = sqlx::query(
        "INSERT INTO parents (name, nik, birth_place, birth_date, occupation_id, income) \
         VALUES ('Siti', '3201010101010099', 'Bandung', '1982-01-01', $1, 'RICH')",
    )
    .bind(Uuid::new_v4())
    .execute(pool)
    .await;
    assert_pg_code(bad_income, "23514")?;

    let bad_relation = sqlx::query(
        "INSERT INTO student_parents (student_id, parent_id, relation) \
         VALUES ($1, $2, 'UNCLE')",
    )
    .bind(student_id)
    .bind(parent_id)
    .execute(pool)
    .await;
    assert_pg_code(bad_relation, "23514")?;

    let bad_enrollment = sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, 'SUSPENDED')",
    )
    .bind(student_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .execute(pool)
    .await;
    assert_pg_code(bad_enrollment, "23514")
}

async fn assert_participant_and_hold_uniques(
    pool: &PgPool,
    student_a: Uuid,
    student_b: Uuid,
) -> TestResult {
    let semester_id = Uuid::new_v4();
    let academic_year_id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO student_participant_numbers \
         (student_id, semester_id, grade_level, ordinal, number) \
         VALUES ($1, $2, 7, 1, '241-261-07-001')",
    )
    .bind(student_a)
    .bind(semester_id)
    .execute(pool)
    .await?;

    let dup_ordinal = sqlx::query(
        "INSERT INTO student_participant_numbers \
         (student_id, semester_id, grade_level, ordinal, number) \
         VALUES ($1, $2, 7, 1, '241-261-07-001')",
    )
    .bind(student_b)
    .bind(semester_id)
    .execute(pool)
    .await;
    assert_pg_code(dup_ordinal, "23505")?;

    let dup_student_sem = sqlx::query(
        "INSERT INTO student_participant_numbers \
         (student_id, semester_id, grade_level, ordinal, number) \
         VALUES ($1, $2, 7, 2, '241-261-07-002')",
    )
    .bind(student_a)
    .bind(semester_id)
    .execute(pool)
    .await;
    assert_pg_code(dup_student_sem, "23505")?;

    sqlx::query(
        "INSERT INTO student_graduation_holds (student_id, academic_year_id, reason) \
         VALUES ($1, $2, 'Tunggakan administrasi')",
    )
    .bind(student_a)
    .bind(academic_year_id)
    .execute(pool)
    .await?;

    let dup_hold = sqlx::query(
        "INSERT INTO student_graduation_holds (student_id, academic_year_id, reason) \
         VALUES ($1, $2, 'Duplikat')",
    )
    .bind(student_a)
    .bind(academic_year_id)
    .execute(pool)
    .await;
    assert_pg_code(dup_hold, "23505")
}

async fn assert_parent_link_uniques(
    pool: &PgPool,
    student_id: Uuid,
    parent_id: Uuid,
) -> TestResult {
    let dup_nik = sqlx::query(
        "INSERT INTO parents (name, nik, birth_place, birth_date, occupation_id) \
         VALUES ('Dup', '3201010101010001', 'Bandung', '1980-05-10', $1)",
    )
    .bind(Uuid::new_v4())
    .execute(pool)
    .await;
    assert_pg_code(dup_nik, "23505")?;

    sqlx::query(
        "INSERT INTO student_parents (student_id, parent_id, relation, is_primary) \
         VALUES ($1, $2, 'FATHER', true)",
    )
    .bind(student_id)
    .bind(parent_id)
    .execute(pool)
    .await?;

    let dup_link = sqlx::query(
        "INSERT INTO student_parents (student_id, parent_id, relation) \
         VALUES ($1, $2, 'GUARDIAN')",
    )
    .bind(student_id)
    .bind(parent_id)
    .execute(pool)
    .await;
    assert_pg_code(dup_link, "23505")
}

async fn assert_enrollment_graduation_uniques(pool: &PgPool, student_id: Uuid) -> TestResult {
    let semester_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id) \
         VALUES ($1, $2, $3)",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .execute(pool)
    .await?;

    let dup_enrollment = sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id) \
         VALUES ($1, $2, $3)",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .execute(pool)
    .await;
    assert_pg_code(dup_enrollment, "23505")?;

    let academic_year_id = Uuid::new_v4();
    sqlx::query("INSERT INTO student_graduations (student_id, academic_year_id) VALUES ($1, $2)")
        .bind(student_id)
        .bind(academic_year_id)
        .execute(pool)
        .await?;

    let dup_grad = sqlx::query(
        "INSERT INTO student_graduations (student_id, academic_year_id) VALUES ($1, $2)",
    )
    .bind(student_id)
    .bind(academic_year_id)
    .execute(pool)
    .await;
    assert_pg_code(dup_grad, "23505")
}

#[sqlx::test(migrations = "./migrations")]
async fn migration_allows_multiple_empty_nis_nisn_but_rejects_duplicate_non_empty(
    pool: PgPool,
) -> TestResult {
    assert_all_tables_present(&pool).await?;

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    sqlx::query("INSERT INTO students (user_id, nis, nisn) VALUES ($1, '', ''), ($2, '', '')")
        .bind(u1)
        .bind(u2)
        .execute(&pool)
        .await?;

    let active_id = insert_student(&pool, "241001", "0098765432").await?;

    let dup_nis = sqlx::query(
        "INSERT INTO students (user_id, nis, nisn) VALUES ($1, '241001', '0098765433')",
    )
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await;
    assert_pg_code(dup_nis, "23505")?;

    let dup_nisn = sqlx::query(
        "INSERT INTO students (user_id, nis, nisn) VALUES ($1, '241002', '0098765432')",
    )
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await;
    assert_pg_code(dup_nisn, "23505")?;

    sqlx::query("UPDATE students SET deleted_at = now() WHERE id = $1")
        .bind(active_id)
        .execute(&pool)
        .await?;
    insert_student(&pool, "241001", "0098765432").await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn migration_enforces_all_five_enum_checks_and_unique_constraints(
    pool: PgPool,
) -> TestResult {
    let student_a = insert_student(&pool, "241101", "0098765501").await?;
    let student_b = insert_student(&pool, "241102", "0098765502").await?;
    let parent_id = insert_parent(&pool, "3201010101010001").await?;

    assert_student_checks(&pool).await?;
    assert_parent_and_enrollment_checks(&pool, student_a, parent_id).await?;
    assert_participant_and_hold_uniques(&pool, student_a, student_b).await?;
    assert_parent_link_uniques(&pool, student_a, parent_id).await?;
    assert_enrollment_graduation_uniques(&pool, student_a).await
}

#[test]
fn config_uses_expected_defaults() -> TestResult {
    let env = base_env();
    let cfg = StudentConfig::from_env_with(|key| env.get(key).cloned())?;
    assert_eq!(cfg.platform.port, 3900);
    assert_eq!(cfg.platform.tokio_worker_threads, 1);
    assert_eq!(cfg.platform.school_time_zone, jakarta_tz());
    assert_eq!(cfg.platform.db.max_connections, 5);
    assert_eq!(cfg.academic_service_url, "http://127.0.0.1:3200");
    assert_eq!(cfg.assessment_service_url, "http://127.0.0.1:4000");
    assert_eq!(cfg.profile_lookup_cache_ttl, Duration::from_millis(60_000));
    assert_eq!(cfg.profile_lookup_cache_max_entries, 2_000);
    assert_eq!(cfg.upstream_timeout, Duration::from_millis(10_000));
    assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(60));
    assert_eq!(cfg.password_hash_concurrency, 2);
    Ok(())
}

#[test]
fn config_clamps_bounds_and_disables_cache() -> TestResult {
    let mut low = base_env();
    low.insert("BULK_REQUEST_TIMEOUT_SECS", "5".to_owned());
    low.insert("PASSWORD_HASH_CONCURRENCY", "0".to_owned());
    low.insert("PROFILE_LOOKUP_CACHE_TTL_MS", "0".to_owned());
    low.insert("PROFILE_LOOKUP_CACHE_MAX_ENTRIES", "0".to_owned());
    let low_cfg = StudentConfig::from_env_with(|key| low.get(key).cloned())?;
    assert_eq!(low_cfg.bulk_request_timeout, Duration::from_secs(15));
    assert_eq!(low_cfg.password_hash_concurrency, 1);
    assert_eq!(low_cfg.profile_lookup_cache_ttl, Duration::ZERO);
    assert_eq!(low_cfg.profile_lookup_cache_max_entries, 0);

    let mut high = base_env();
    high.insert("BULK_REQUEST_TIMEOUT_SECS", "999".to_owned());
    high.insert("PASSWORD_HASH_CONCURRENCY", "4".to_owned());
    let high_cfg = StudentConfig::from_env_with(|key| high.get(key).cloned())?;
    assert_eq!(high_cfg.bulk_request_timeout, Duration::from_secs(300));
    assert_eq!(high_cfg.password_hash_concurrency, 4);
    Ok(())
}

#[test]
fn config_rejects_missing_service_urls_and_invalid_numbers() {
    let mut no_academic = base_env();
    no_academic.remove("ACADEMIC_SERVICE_URL");
    let err = StudentConfig::from_env_with(|key| no_academic.get(key).cloned());
    assert!(matches!(
        err,
        Err(ConfigError::Missing("ACADEMIC_SERVICE_URL"))
    ));

    let mut blank_assessment = base_env();
    blank_assessment.insert("ASSESSMENT_SERVICE_URL", "   ".to_owned());
    let err = StudentConfig::from_env_with(|key| blank_assessment.get(key).cloned());
    assert!(matches!(
        err,
        Err(ConfigError::Missing("ASSESSMENT_SERVICE_URL"))
    ));

    let mut invalid_timeout = base_env();
    invalid_timeout.insert("BULK_REQUEST_TIMEOUT_SECS", "not-a-number".to_owned());
    let err = StudentConfig::from_env_with(|key| invalid_timeout.get(key).cloned());
    assert!(matches!(
        err,
        Err(ConfigError::Invalid("BULK_REQUEST_TIMEOUT_SECS", _))
    ));
}
