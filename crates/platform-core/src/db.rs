use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::config::DbConfig;

const STATEMENT_TIMEOUT: &str = "60s";

pub async fn create_pool(cfg: &DbConfig) -> Result<PgPool, sqlx::Error> {
    let connection = cfg.url.parse::<PgConnectOptions>()?;
    connect(
        cfg,
        connection.options([("statement_timeout", STATEMENT_TIMEOUT)]),
    )
    .await
}

pub async fn create_command_pool(cfg: &DbConfig) -> Result<PgPool, sqlx::Error> {
    connect(cfg, cfg.url.parse()?).await
}

async fn connect(cfg: &DbConfig, connection: PgConnectOptions) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .min_connections(0)
        .max_connections(cfg.max_connections)
        .idle_timeout(cfg.idle_timeout)
        .acquire_timeout(cfg.acquire_timeout)
        .connect_with(connection)
        .await
}
