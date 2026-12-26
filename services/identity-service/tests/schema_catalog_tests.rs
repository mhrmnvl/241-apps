use std::collections::HashMap;

use identity_service::catalog;
use identity_service::config::{IdentityConfig, parse_sso_apps};
use sqlx::PgPool;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[sqlx::test(migrations = "./migrations")]
async fn migration_seeds_lightweight_reference_rows_and_enforces_enum_checks(
    pool: PgPool,
) -> TestResult {
    let religions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM religions")
        .fetch_one(&pool)
        .await?;
    let blood_types: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM blood_types")
        .fetch_one(&pool)
        .await?;
    let categories: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM file_categories WHERE code = 'PROFILE_AVATAR'")
            .fetch_one(&pool)
            .await?;
    assert_eq!(religions, 6);
    assert_eq!(blood_types, 8);
    assert_eq!(categories, 1);

    let bad =
        sqlx::query("INSERT INTO regions (code, name, level) VALUES ('99', 'Bad', 'INVALID')")
            .execute(&pool)
            .await;
    assert!(bad.is_err());
    Ok(())
}

#[test]
fn catalog_merges_468_unique_permissions_35_roles_and_13_sso_apps() {
    let perms = catalog::system_permissions();
    assert_eq!(perms.len(), 468);
    assert_eq!(catalog::break_glass_role_code(), "SUPER_ADMIN");
    assert_eq!(catalog::applicant_role_code(), "APPLICANT");
    assert_eq!(catalog::native_exam_role_codes(), &["STUDENT", "TEACHER"]);
    assert!(
        perms
            .iter()
            .any(|p| p.code == "correspondence-letters.read")
    );
    assert!(perms.iter().any(|p| p.code == "library-catalog.read"));
    assert!(perms.iter().any(|p| p.code == "counseling-cases.read"));
    assert_eq!(catalog::default_roles().len(), 35);
    assert!(
        catalog::default_roles()
            .iter()
            .any(|r| r.code == "LIBRARIAN")
    );
    assert_eq!(catalog::sso_app_keys().len(), 13);
    assert_eq!(catalog::app_for_module("library-catalog"), "library");
    assert_eq!(
        catalog::app_for_module("correspondence-letters"),
        "correspondence"
    );
    assert_eq!(catalog::app_for_module("counseling-cases"), "counseling");
}

#[test]
fn every_permission_has_a_name_for_its_app_module_and_action() {
    for permission in catalog::system_permissions() {
        let app = catalog::app_for_module(&permission.module);
        assert!(catalog::app_label(app).is_some(), "{}", permission.code);
        assert!(
            catalog::module_label(&permission.module).is_some(),
            "{}",
            permission.code
        );
        assert!(
            catalog::action_label(&permission.action).is_some(),
            "{}",
            permission.code
        );
    }
}

#[test]
fn only_operator_and_academic_admin_act_for_every_class() {
    for permission in ["assessment-items.rdm-push-all", "persis-reports.manage"] {
        assert!(
            catalog::system_permissions()
                .iter()
                .any(|known| known.code == permission)
        );
        let holders: Vec<_> = catalog::default_roles()
            .iter()
            .filter(|role| role.grants.iter().any(|grant| grant == permission))
            .map(|role| role.code.as_str())
            .collect();
        assert_eq!(holders, ["ACADEMIC_ADMIN", "OPERATOR"], "{permission}");
    }
}

#[test]
fn every_role_that_asks_for_leave_reads_the_leave_types() {
    let without: Vec<_> = catalog::default_roles()
        .iter()
        .filter(|role| role.grants.iter().any(|g| g == "leave-requests.create"))
        .filter(|role| !role.grants.iter().any(|g| g == "leave-types.read"))
        .map(|role| &role.code)
        .collect();
    assert!(without.is_empty(), "{without:?}");
}

fn holders(code: &str) -> Vec<&'static str> {
    catalog::default_roles()
        .iter()
        .filter(|role| role.grants.iter().any(|grant| grant == code))
        .map(|role| role.code.as_str())
        .collect()
}

#[test]
fn only_inventory_and_facilities_decide_asset_loans_by_default() {
    assert_eq!(
        holders("inventory-approvals.update"),
        ["INVENTORY_ADMIN", "VICE_PRINCIPAL_FACILITIES"]
    );
}

#[test]
fn only_office_roles_read_personal_data_by_default() {
    assert_eq!(
        holders("students.read-personal"),
        [
            "ACADEMIC_ADMIN",
            "OPERATOR",
            "PRINCIPAL",
            "STUDENT_AFFAIRS_STAFF",
            "VICE_PRINCIPAL_STUDENT_AFFAIRS"
        ]
    );
    assert_eq!(
        holders("employees.read-personal"),
        [
            "EMPLOYEE_ADMIN",
            "PAYROLL_ADMIN",
            "OPERATOR",
            "PRINCIPAL",
            "HEAD_OF_ADMINISTRATION"
        ]
    );
}

async fn grants_of(pool: &PgPool, role: &str) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT p.code FROM role_permissions g
         JOIN permissions p ON p.id = g.permission_id
         JOIN roles r ON r.id = g.role_id
         WHERE r.code = $1 ORDER BY p.code",
    )
    .bind(role)
    .fetch_all(pool)
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_permission_reaches_existing_default_roles_once(pool: PgPool) -> TestResult {
    let new = ["students.read-personal", "employees.read-personal"];
    catalog::sync::sync_catalog(&pool).await?;
    sqlx::query("DELETE FROM permissions WHERE code = ANY($1)")
        .bind(new.as_slice())
        .execute(&pool)
        .await?;
    sqlx::query(
        "DELETE FROM role_permissions g USING roles r, permissions p
         WHERE r.id = g.role_id AND p.id = g.permission_id
           AND r.code = 'OPERATOR' AND p.code = 'students.delete'",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "WITH made AS (
             INSERT INTO roles (name, code, description, is_system, updated_at)
             VALUES ('Panitia', 'COMMITTEE', 'Made by the school', false, now()) RETURNING id)
         INSERT INTO role_permissions (role_id, permission_id)
         SELECT made.id, p.id FROM made, permissions p WHERE p.code = 'students.read'",
    )
    .execute(&pool)
    .await?;

    catalog::sync::sync_catalog(&pool).await?;
    let operator = grants_of(&pool, "OPERATOR").await?;
    assert!(new.iter().all(|code| operator.iter().any(|g| g == code)));
    assert!(!operator.iter().any(|g| g == "students.delete"));
    for role in ["TEACHER", "HOMEROOM_TEACHER"] {
        let grants = grants_of(&pool, role).await?;
        assert_ne!(grants.len(), 0);
        assert!(!grants.iter().any(|g| new.contains(&g.as_str())), "{role}");
    }
    assert_eq!(grants_of(&pool, "COMMITTEE").await?, ["students.read"]);

    sqlx::query(
        "DELETE FROM role_permissions g USING roles r, permissions p
         WHERE r.id = g.role_id AND p.id = g.permission_id
           AND r.code = 'PRINCIPAL' AND p.code = ANY($1)",
    )
    .bind(new.as_slice())
    .execute(&pool)
    .await?;
    let again = catalog::sync::sync_catalog(&pool).await?;
    assert_eq!(again.newly_granted_permissions, 0);
    let principal = grants_of(&pool, "PRINCIPAL").await?;
    assert!(!principal.iter().any(|g| new.contains(&g.as_str())));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn existing_operator_and_principal_lose_only_the_loan_decision(pool: PgPool) -> TestResult {
    let migration = include_str!("../migrations/0005_limit_inventory_approval_roles.sql");
    let decision = "inventory-approvals.update".to_owned();
    catalog::sync::sync_catalog(&pool).await?;
    sqlx::query(
        "INSERT INTO roles (name, code, updated_at) VALUES ('Panitia', 'COMMITTEE', now())",
    )
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_id)
         SELECT r.id, p.id FROM roles r, permissions p
         WHERE r.code IN ('OPERATOR', 'PRINCIPAL', 'COMMITTEE') AND p.code = $1
         ON CONFLICT DO NOTHING",
    )
    .bind(&decision)
    .execute(&pool)
    .await?;
    let before = grants_of(&pool, "PRINCIPAL").await?;

    for _ in 0..2 {
        sqlx::raw_sql(migration).execute(&pool).await?;
    }

    let principal = grants_of(&pool, "PRINCIPAL").await?;
    assert_eq!(principal.len() + 1, before.len());
    assert!(!principal.contains(&decision));
    assert!(!grants_of(&pool, "OPERATOR").await?.contains(&decision));
    for role in ["INVENTORY_ADMIN", "VICE_PRINCIPAL_FACILITIES", "COMMITTEE"] {
        assert!(grants_of(&pool, role).await?.contains(&decision), "{role}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_existing_subject_teacher_no_longer_records_attendance(pool: PgPool) -> TestResult {
    let migration = include_str!("../migrations/0011_teachers_read_attendance.sql");
    let record = "attendances.manage".to_owned();
    catalog::sync::sync_catalog(&pool).await?;
    sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_id)
         SELECT r.id, p.id FROM roles r, permissions p WHERE r.code = 'TEACHER' AND p.code = $1",
    )
    .bind(&record)
    .execute(&pool)
    .await?;
    let before = grants_of(&pool, "TEACHER").await?;
    sqlx::raw_sql(migration).execute(&pool).await?;
    let teacher = grants_of(&pool, "TEACHER").await?;
    assert_eq!(teacher.len() + 1, before.len());
    assert!(!teacher.contains(&record));
    for role in ["HOMEROOM_TEACHER", "OPERATOR"] {
        assert!(grants_of(&pool, role).await?.contains(&record), "{role}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_old_code_of_the_employee_admin_role_is_renamed_once(pool: PgPool) -> TestResult {
    let migration = include_str!("../migrations/0004_rename_hr_admin_role.sql");
    let role: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO roles (code, name, updated_at) VALUES ('HR_ADMIN', 'Admin Kepegawaian', now()) \
         RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    for _ in 0..2 {
        sqlx::raw_sql(migration).execute(&pool).await?;
    }
    catalog::sync::sync_catalog(&pool).await?;
    let ids: Vec<uuid::Uuid> =
        sqlx::query_scalar("SELECT id FROM roles WHERE code IN ('HR_ADMIN', 'EMPLOYEE_ADMIN')")
            .fetch_all(&pool)
            .await?;
    assert_eq!(ids, vec![role]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn sync_catalog_seed_admin_and_seed_regions_are_idempotent(pool: PgPool) -> TestResult {
    let first = catalog::sync::sync_catalog(&pool).await?;
    let second = catalog::sync::sync_catalog(&pool).await?;
    assert_eq!(first.total_permissions, 468);
    assert_eq!(first.newly_created_roles, 35);
    assert_eq!(second.newly_created_roles, 0);

    let short_err = catalog::seed_admin::seed_admin(&pool, "short", false, |raw| {
        Ok(format!("$argon2id$stub${raw}"))
    })
    .await;
    assert!(short_err.is_err());

    let admin_id = catalog::seed_admin::seed_admin(&pool, "InitialPass123!", false, |raw| {
        Ok(format!("$argon2id$v=19$m=19456,t=2,p=1$salt${raw}"))
    })
    .await?;
    let hash_one: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(admin_id)
        .fetch_one(&pool)
        .await?;

    let same_id = catalog::seed_admin::seed_admin(&pool, "DifferentPass456!", false, |raw| {
        Ok(format!("$argon2id$v=19$m=19456,t=2,p=1$salt${raw}"))
    })
    .await?;
    assert_eq!(admin_id, same_id);
    let hash_two: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(admin_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(hash_one, hash_two);

    catalog::seed_admin::seed_admin(&pool, "DifferentPass456!", true, |raw| {
        Ok(format!("$argon2id$v=19$m=19456,t=2,p=1$salt${raw}"))
    })
    .await?;
    let hash_three: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(admin_id)
        .fetch_one(&pool)
        .await?;
    assert_ne!(hash_one, hash_three);

    let tsv = "32\tJawa Barat\tPROVINCE\t\n32.04\tKabupaten Bandung\tREGENCY\t32\n";
    let first_reg = catalog::seed_regions::seed_regions_from_reader(&pool, tsv.as_bytes()).await?;
    let second_reg = catalog::seed_regions::seed_regions_from_reader(&pool, tsv.as_bytes()).await?;
    assert_eq!(first_reg, 2);
    assert_eq!(second_reg, 2);
    Ok(())
}

fn base_env_map() -> HashMap<String, String> {
    HashMap::from([
        (
            "DATABASE_URL".to_owned(),
            "postgresql://mts241:mts241@127.0.0.1:5433/identity".to_owned(),
        ),
        ("NODE_ENV".to_owned(), "development".to_owned()),
        ("JWT_SECRET".to_owned(), "1a2b3c4d".repeat(8)),
        (
            "PROVISIONING_SERVICE_TOKEN".to_owned(),
            "9e8f7a6b".repeat(8),
        ),
        (
            "SSO_ACCOUNTS_ORIGIN".to_owned(),
            "http://localhost:5180".to_owned(),
        ),
        (
            "SSO_APPS".to_owned(),
            "account=http://localhost:5180/oauth/callback".to_owned(),
        ),
    ])
}

#[test]
fn config_validates_sso_apps_and_dev_defaults() -> TestResult {
    assert!(parse_sso_apps("library=http://localhost:5183/oauth/callback").is_err());
    let parsed = parse_sso_apps(
        "account=http://localhost:5180/oauth/callback,library=http://localhost:5183/oauth/callback",
    )?;
    assert_eq!(parsed.len(), 2);

    let dev_cfg = IdentityConfig::from_map(&base_env_map())?;
    assert_eq!(dev_cfg.port, 3000);
    assert!(dev_cfg.storage.is_none());
    assert!(dev_cfg.google_oauth.is_none());
    assert!(dev_cfg.resend.api_key.is_none());
    Ok(())
}

#[test]
fn config_enforces_production_rules() -> TestResult {
    let mut env = base_env_map();
    env.insert("NODE_ENV".to_owned(), "production".to_owned());
    assert!(IdentityConfig::from_map(&env).is_err());

    env.insert(
        "JWT_SECRET".to_owned(),
        "prod-random-secret-key-at-least-32-characters-long".to_owned(),
    );
    env.insert(
        "PROVISIONING_SERVICE_TOKEN".to_owned(),
        "prod-random-provisioning-token-32-characters-long".to_owned(),
    );
    env.insert(
        "SSO_ACCOUNTS_ORIGIN".to_owned(),
        "https://accounts.mts241.sch.id".to_owned(),
    );
    env.insert(
        "SSO_APPS".to_owned(),
        "account=https://accounts.mts241.sch.id/oauth/callback".to_owned(),
    );
    env.insert(
        "FRONTEND_URL".to_owned(),
        "https://accounts.mts241.sch.id".to_owned(),
    );
    let prod_cfg = IdentityConfig::from_map(&env)?;
    assert!(prod_cfg.is_production());

    env.insert("FRONTEND_URL".to_owned(), "*".to_owned());
    assert!(IdentityConfig::from_map(&env).is_err());
    Ok(())
}
