use std::time::Duration;

use platform_core::config::DbConfig;
use platform_core::db::{create_command_pool, create_pool};
use sqlx::PgPool;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn config() -> Result<DbConfig, std::env::VarError> {
    Ok(DbConfig {
        url: std::env::var("DATABASE_URL")?,
        max_connections: 1,
        idle_timeout: Duration::from_secs(5),
        acquire_timeout: Duration::from_secs(5),
    })
}

async fn statement_timeout(pool: &PgPool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("SHOW statement_timeout")
        .fetch_one(pool)
        .await
}

#[tokio::test]
async fn a_service_connection_stops_a_query_after_one_minute() -> TestResult {
    let pool = create_pool(&config()?).await?;
    assert_eq!(statement_timeout(&pool).await?, "1min");
    Ok(())
}

#[tokio::test]
async fn a_command_connection_has_no_query_limit() -> TestResult {
    let pool = create_command_pool(&config()?).await?;
    assert_eq!(statement_timeout(&pool).await?, "0");
    Ok(())
}
