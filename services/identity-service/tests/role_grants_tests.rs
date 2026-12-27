use identity_service::catalog;
use sqlx::PgPool;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const MIGRATION: &str = include_str!("../migrations/0012_academic_admin_reads_employees.sql");

async fn readers(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT r.code FROM role_permissions g
         JOIN permissions p ON p.id = g.permission_id
         JOIN roles r ON r.id = g.role_id
         WHERE p.code = 'employees.read' ORDER BY r.code",
    )
    .fetch_all(pool)
    .await
}

#[test]
fn the_academic_admin_reads_employees_but_not_their_personal_data() {
    let role = catalog::default_roles()
        .iter()
        .find(|role| role.code == "ACADEMIC_ADMIN");
    let grants = role.map_or_default(|role| role.grants.as_slice());
    assert!(grants.iter().any(|grant| grant == "employees.read"));
    assert!(
        !grants
            .iter()
            .any(|grant| grant == "employees.read-personal")
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn an_existing_academic_admin_gets_the_permission_once(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let expected = readers(&pool).await?;
    sqlx::query(
        "DELETE FROM role_permissions g USING roles r, permissions p
         WHERE r.id = g.role_id AND p.id = g.permission_id
           AND r.code = 'ACADEMIC_ADMIN' AND p.code = 'employees.read'",
    )
    .execute(&pool)
    .await?;
    assert!(!readers(&pool).await?.contains(&"ACADEMIC_ADMIN".to_owned()));

    for _ in 0..2 {
        sqlx::raw_sql(MIGRATION).execute(&pool).await?;
    }

    assert_eq!(readers(&pool).await?, expected);
    Ok(())
}
