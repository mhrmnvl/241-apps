use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use employee_service::clients::academic_lookup::HttpAcademicLookup;
use employee_service::clients::account_provisioning::HttpAccountProvisioning;
use employee_service::clients::presence_lookup::HttpPresenceLookup;
use employee_service::config::EmployeeConfig;
use employee_service::state::EmployeeState;
use jiff_sqlx::ToSqlx;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::config::ConfigError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::password::PasswordHasher;
use platform_core::profiles::{FullProfile, ProfileBatchClient};
use platform_core::provisioning::HasProvisioningToken;
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn assert_pg_code(err: &sqlx::Error, expected: &str) {
    let code = err
        .as_database_error()
        .and_then(sqlx::error::DatabaseError::code);
    assert_eq!(code.as_deref(), Some(expected), "unexpected error: {err}");
}

async fn insert_test_employee(
    pool: &PgPool,
    nip: Option<&str>,
    nuptk: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    let et_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM employment_types WHERE code = 'PNS' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    sqlx::query_scalar(
        "INSERT INTO employees (user_id, nip, nuptk, employment_type_id) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(nip)
    .bind(nuptk)
    .bind(et_id)
    .fetch_one(pool)
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn seeds_6_employment_types_3_categories_15_positions(pool: PgPool) -> TestResult {
    let et: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM employment_types WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    let cat: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM position_categories WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    let pos: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM positions WHERE deleted_at IS NULL")
        .fetch_one(&pool)
        .await?;
    assert_eq!((et, cat, pos), (6, 3, 15));

    let codes: Vec<String> = sqlx::query_scalar(
        "SELECT code FROM employment_types WHERE deleted_at IS NULL ORDER BY code ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(codes, vec!["GTT", "GTY", "PNS", "PPPK", "PTT", "PTY"]);

    let by_cat: Vec<(String, i64)> = sqlx::query_as(
        "SELECT c.code, COUNT(p.id) \
         FROM position_categories c \
         LEFT JOIN positions p ON p.category_id = c.id AND p.deleted_at IS NULL \
         WHERE c.deleted_at IS NULL \
         GROUP BY c.code \
         ORDER BY c.code ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        by_cat,
        vec![
            ("EDUCATION_STAFF".to_owned(), 11),
            ("EDUCATOR".to_owned(), 1),
            ("LEADERSHIP".to_owned(), 3),
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employment_types_partial_unique_allows_reinsert_after_soft_delete(
    pool: PgPool,
) -> TestResult {
    let dup = sqlx::query("INSERT INTO employment_types (code, name) VALUES ('pns', 'Duplicate')")
        .execute(&pool)
        .await
        .err()
        .ok_or("expected duplicate active LOWER(code) to fail")?;
    assert_pg_code(&dup, "23505");

    let created_id: Uuid = sqlx::query_scalar(
        "INSERT INTO employment_types (code, name) VALUES ('KONTRAK', 'Kontrak') RETURNING id",
    )
    .fetch_one(&pool)
    .await?;

    sqlx::query("UPDATE employment_types SET deleted_at = now() WHERE id = $1")
        .bind(created_id)
        .execute(&pool)
        .await?;

    sqlx::query("INSERT INTO employment_types (code, name) VALUES ('kontrak', 'Kontrak Baru')")
        .execute(&pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employee_positions_enforces_active_pair_and_single_primary(pool: PgPool) -> TestResult {
    let emp_id = insert_test_employee(&pool, Some("198001012005011001"), None).await?;
    let positions: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM positions WHERE deleted_at IS NULL ORDER BY name ASC LIMIT 2",
    )
    .fetch_all(&pool)
    .await?;
    let pos1 = *positions.first().ok_or("missing seeded position 1")?;
    let pos2 = *positions.get(1).ok_or("missing seeded position 2")?;
    let hire = jiff::civil::date(2025, 7, 1).to_sqlx();

    let link_id: Uuid = sqlx::query_scalar(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary) \
         VALUES ($1, $2, $3, true) RETURNING id",
    )
    .bind(emp_id)
    .bind(pos1)
    .bind(hire)
    .fetch_one(&pool)
    .await?;

    let dup_pair = sqlx::query(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary) \
         VALUES ($1, $2, $3, false)",
    )
    .bind(emp_id)
    .bind(pos1)
    .bind(hire)
    .execute(&pool)
    .await
    .err()
    .ok_or("expected duplicate active pair to fail")?;
    assert_pg_code(&dup_pair, "23505");

    let dup_primary = sqlx::query(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary) \
         VALUES ($1, $2, $3, true)",
    )
    .bind(emp_id)
    .bind(pos2)
    .bind(hire)
    .execute(&pool)
    .await
    .err()
    .ok_or("expected second active primary to fail")?;
    assert_pg_code(&dup_primary, "23505");

    sqlx::query("UPDATE employee_positions SET deleted_at = now() WHERE id = $1")
        .bind(link_id)
        .execute(&pool)
        .await?;

    sqlx::query(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary) \
         VALUES ($1, $2, $3, true)",
    )
    .bind(emp_id)
    .bind(pos1)
    .bind(hire)
    .execute(&pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn salary_components_enforces_driver_coherence(pool: PgPool) -> TestResult {
    let missing_driver = sqlx::query(
        "INSERT INTO salary_components (code, name, type, driver) \
         VALUES ('ATT_BAD', 'Bad Att', 'ATTENDANCE_DRIVEN', NULL)",
    )
    .execute(&pool)
    .await
    .err()
    .ok_or("expected ATTENDANCE_DRIVEN with NULL driver to fail")?;
    assert_pg_code(&missing_driver, "23514");

    let base_with_driver = sqlx::query(
        "INSERT INTO salary_components (code, name, type, driver) \
         VALUES ('BASE_BAD', 'Bad Base', 'BASE', 'PRESENT_DAYS')",
    )
    .execute(&pool)
    .await
    .err()
    .ok_or("expected BASE with driver to fail")?;
    assert_pg_code(&base_with_driver, "23514");

    let allow_with_driver = sqlx::query(
        "INSERT INTO salary_components (code, name, type, driver) \
         VALUES ('ALW_BAD', 'Bad Allowance', 'ALLOWANCE', 'LATE_COUNT')",
    )
    .execute(&pool)
    .await
    .err()
    .ok_or("expected ALLOWANCE with driver to fail")?;
    assert_pg_code(&allow_with_driver, "23514");

    sqlx::query(
        "INSERT INTO salary_components (code, name, type, driver) VALUES \
         ('GAJI_POKOK', 'Gaji Pokok', 'BASE', NULL), \
         ('UANG_HADIR', 'Uang Hadir', 'ATTENDANCE_DRIVEN', 'PRESENT_DAYS'), \
         ('POT_TETAP', 'Potongan Tetap', 'DEDUCTION', NULL), \
         ('POT_ALFA', 'Potongan Alfa', 'DEDUCTION', 'ABSENT_DAYS')",
    )
    .execute(&pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn salary_assignments_enforces_exclusive_nominal_and_date_range(pool: PgPool) -> TestResult {
    let comp_id: Uuid = sqlx::query_scalar(
        "INSERT INTO salary_components (code, name, type, driver) \
         VALUES ('GP_TEST', 'Gaji Pokok', 'BASE', NULL) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let user_id = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let from = jiff::civil::date(2026, 5, 1).to_sqlx();
    let before = jiff::civil::date(2026, 4, 30).to_sqlx();

    let both_set = sqlx::query(
        "INSERT INTO salary_assignments (user_id, component_id, amount, rate, effective_from, created_by_id) \
         VALUES ($1, $2, 100000, 5000, $3, $4)",
    )
    .bind(user_id)
    .bind(comp_id)
    .bind(from)
    .bind(actor_id)
    .execute(&pool)
    .await
    .err()
    .ok_or("expected both amount and rate set to fail")?;
    assert_pg_code(&both_set, "23514");

    let both_null = sqlx::query(
        "INSERT INTO salary_assignments (user_id, component_id, amount, rate, effective_from, created_by_id) \
         VALUES ($1, $2, NULL, NULL, $3, $4)",
    )
    .bind(user_id)
    .bind(comp_id)
    .bind(from)
    .bind(actor_id)
    .execute(&pool)
    .await
    .err()
    .ok_or("expected both amount and rate NULL to fail")?;
    assert_pg_code(&both_null, "23514");

    let bad_dates = sqlx::query(
        "INSERT INTO salary_assignments (user_id, component_id, amount, effective_from, effective_to, created_by_id) \
         VALUES ($1, $2, 100000, $3, $4, $5)",
    )
    .bind(user_id)
    .bind(comp_id)
    .bind(from)
    .bind(before)
    .bind(actor_id)
    .execute(&pool)
    .await
    .err()
    .ok_or("expected effective_to < effective_from to fail")?;
    assert_pg_code(&bad_dates, "23514");

    sqlx::query(
        "INSERT INTO salary_assignments (user_id, component_id, amount, effective_from, effective_to, created_by_id) \
         VALUES ($1, $2, 3000000, $3, $3, $4)",
    )
    .bind(user_id)
    .bind(comp_id)
    .bind(from)
    .bind(actor_id)
    .execute(&pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payroll_runs_and_payslips_enforce_constraints_and_allow_negative_net(
    pool: PgPool,
) -> TestResult {
    let actor_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO payroll_runs (year, month, kind, sequence, created_by_id) \
         VALUES (2026, 5, 'ORIGINAL', 1, $1) RETURNING id",
    )
    .bind(actor_id)
    .fetch_one(&pool)
    .await?;

    let second_active_original = sqlx::query(
        "INSERT INTO payroll_runs (year, month, kind, sequence, created_by_id) \
         VALUES (2026, 5, 'ORIGINAL', 2, $1)",
    )
    .bind(actor_id)
    .execute(&pool)
    .await
    .err()
    .ok_or("expected second active ORIGINAL to fail")?;
    assert_pg_code(&second_active_original, "23505");

    let slip_id: Uuid = sqlx::query_scalar(
        "INSERT INTO payslips (payroll_run_id, user_id, gross_amount, deduction_amount, net_amount) \
         VALUES ($1, $2, 100000, 250000, -150000) RETURNING id",
    )
    .bind(run_id)
    .bind(user_id)
    .fetch_one(&pool)
    .await?;

    sqlx::query(
        "INSERT INTO payslip_lines (payslip_id, component_code, component_name, component_type, amount) \
         VALUES ($1, 'POT_PINJ', 'Potongan Pinjaman', 'DEDUCTION', 250000)",
    )
    .bind(slip_id)
    .execute(&pool)
    .await?;

    sqlx::query("UPDATE payroll_runs SET deleted_at = now() WHERE id = $1")
        .bind(run_id)
        .execute(&pool)
        .await?;

    let reused_seq = sqlx::query(
        "INSERT INTO payroll_runs (year, month, kind, sequence, created_by_id) \
         VALUES (2026, 5, 'ORIGINAL', 1, $1)",
    )
    .bind(actor_id)
    .execute(&pool)
    .await
    .err()
    .ok_or("expected non-partial payroll_runs_period_key to reject reused sequence")?;
    assert_pg_code(&reused_seq, "23505");
    Ok(())
}

fn run_config_child(case: &str, extra_env: &[(&str, &str)], omit: &[&str]) -> TestResult {
    let exe = std::env::current_exe()?;
    let mut cmd = Command::new(exe);
    cmd.arg("--exact")
        .arg("employee_config_from_env_applies_defaults_and_clamps_bounds")
        .arg("--nocapture")
        .env_clear()
        .env("EMPLOYEE_CONFIG_CHILD_CASE", case);
    if let Ok(path) = std::env::var("LD_LIBRARY_PATH") {
        cmd.env("LD_LIBRARY_PATH", path);
    }
    let required = [
        (
            "DATABASE_URL",
            "postgresql://mts241:mts241@127.0.0.1:5433/employee",
        ),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:3000"),
        ("PROVISIONING_SERVICE_TOKEN", &"9e8f7a6b".repeat(8)),
        ("ACADEMIC_SERVICE_URL", "http://127.0.0.1:3200"),
        ("PRESENCE_SERVICE_URL", "http://127.0.0.1:3600"),
    ];
    for (k, v) in required {
        if !omit.contains(&k) {
            cmd.env(k, v);
        }
    }
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let out = cmd.output()?;
    assert!(
        out.status.success(),
        "case {case} failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

fn assert_defaults_case() -> TestResult {
    let cfg = EmployeeConfig::from_env()?;
    assert_eq!(cfg.platform.port, 3800);
    assert_eq!(cfg.profile_cache_ttl, Duration::from_secs(60));
    assert_eq!(cfg.profile_cache_max_entries, 2000);
    assert_eq!(cfg.upstream_timeout, Duration::from_secs(10));
    assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(60));
    assert_eq!(cfg.password_hash_concurrency, 2);
    Ok(())
}

fn assert_clamp_low_case() -> TestResult {
    let cfg = EmployeeConfig::from_env()?;
    assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(15));
    assert_eq!(cfg.password_hash_concurrency, 1);
    assert_eq!(cfg.profile_cache_ttl, Duration::ZERO);
    assert_eq!(cfg.profile_cache_max_entries, 0);
    Ok(())
}

fn assert_clamp_high_case() -> TestResult {
    let cfg = EmployeeConfig::from_env()?;
    assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(300));
    assert_eq!(cfg.password_hash_concurrency, 4);
    assert_eq!(cfg.upstream_timeout, Duration::from_millis(2500));
    Ok(())
}

fn assert_config_child_case(case: &str) -> TestResult {
    match case {
        "defaults" => assert_defaults_case(),
        "clamp_low" => assert_clamp_low_case(),
        "clamp_high" => assert_clamp_high_case(),
        "missing_academic" => {
            assert!(matches!(
                EmployeeConfig::from_env(),
                Err(ConfigError::Missing("ACADEMIC_SERVICE_URL"))
            ));
            Ok(())
        }
        "missing_presence" => {
            assert!(matches!(
                EmployeeConfig::from_env(),
                Err(ConfigError::Missing("PRESENCE_SERVICE_URL"))
            ));
            Ok(())
        }
        other => Err(format!("unknown child case: {other}").into()),
    }
}

#[test]
fn employee_config_from_env_applies_defaults_and_clamps_bounds() -> TestResult {
    if let Ok(case) = std::env::var("EMPLOYEE_CONFIG_CHILD_CASE") {
        return assert_config_child_case(&case);
    }
    run_config_child("defaults", &[], &[])?;
    run_config_child(
        "clamp_low",
        &[
            ("BULK_REQUEST_TIMEOUT", "5s"),
            ("PASSWORD_HASH_CONCURRENCY", "0"),
            ("PROFILE_LOOKUP_CACHE_TTL", "0ms"),
            ("PROFILE_LOOKUP_CACHE_MAX_ENTRIES", "0"),
        ],
        &[],
    )?;
    run_config_child(
        "clamp_high",
        &[
            ("BULK_REQUEST_TIMEOUT", "999s"),
            ("PASSWORD_HASH_CONCURRENCY", "4"),
            ("UPSTREAM_TIMEOUT", "2500ms"),
        ],
        &[],
    )?;
    run_config_child("missing_academic", &[], &["ACADEMIC_SERVICE_URL"])?;
    run_config_child("missing_presence", &[], &["PRESENCE_SERVICE_URL"])?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn employee_state_implements_platform_port_traits(pool: PgPool) -> TestResult {
    let http = ServiceClient::build_http_client()?;
    let identity = Arc::new(HttpIdentityClient::new(
        http.clone(),
        "http://127.0.0.1:3000",
        "prov-token".to_owned(),
        IdentityCacheConfig {
            ttl: Duration::from_secs(30),
            timeout: Duration::from_secs(3),
            max_entries: 1000,
            max_concurrent: 100,
        },
    ));
    let audit_log = Arc::new(HttpAuditLogClient::new(
        http.clone(),
        "http://127.0.0.1:3000",
        "prov-token".to_owned(),
        Duration::from_secs(3),
    ));
    let service_client = ServiceClient::new(
        http.clone(),
        "prov-token".to_owned(),
        Duration::from_secs(3),
    );
    let state = EmployeeState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-token".to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        identity,
        audit_log,
        password_hasher: Arc::new(PasswordHasher::new(2)),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            ServiceClient::new(http, "prov-token".to_owned(), Duration::from_secs(3)),
            "http://127.0.0.1:3000",
        )),
        profile_lookup: Arc::new(ProfileBatchClient::<FullProfile>::with_max_entries(
            service_client.clone(),
            "http://127.0.0.1:3000".to_owned(),
            Duration::from_secs(60),
            2000,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            service_client.clone(),
            "http://127.0.0.1:3200",
        )),
        presence_lookup: Arc::new(HttpPresenceLookup::new(
            service_client,
            "http://127.0.0.1:3600",
        )),
    };
    let cloned = state.clone();
    assert_eq!(cloned.provisioning_token(), "prov-token");
    assert_eq!(cloned.bulk_request_timeout, Duration::from_secs(60));
    let _port = cloned.identity_port();
    Ok(())
}
