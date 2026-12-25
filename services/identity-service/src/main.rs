use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

use identity_service::app::build_router;
use identity_service::catalog;
use identity_service::config::{DEFAULT_PORT, IdentityConfig};
use identity_service::modules::auth;
use identity_service::shared::password::hash_argon2id_sync;
use identity_service::state::IdentityState;
use platform_core::config::{ConfigError, DbConfig};
use platform_core::db::{create_command_pool, create_pool};
use platform_core::middleware::{build_runtime, init_tracing};
use platform_core::service_client::ServiceClient;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|a| a == "--healthcheck") {
        if args.iter().any(|a| a == "--report-password-hashes") {
            return build_runtime(1)?.block_on(report_password_hashes());
        }
        if args.iter().any(|a| a == "--migrate") {
            init_tracing();
            return build_runtime(1)?.block_on(run_migrate());
        }
        if args.iter().any(|a| a == "--seed-admin") {
            init_tracing();
            return build_runtime(1)?.block_on(run_seed_admin());
        }
        if let Some(pos) = args.iter().position(|a| a == "--seed-regions") {
            init_tracing();
            let path = args
                .get(pos + 1)
                .cloned()
                .unwrap_or_else(|| "data/regions.tsv".to_owned());
            return build_runtime(1)?.block_on(run_seed_regions(&path));
        }
    }
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = IdentityConfig::from_env()?;
        build_runtime(cfg.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn report_password_hashes() -> Result<(), Box<dyn std::error::Error>> {
    let pool = create_command_pool(&DbConfig::from_env()?).await?;
    let (argon2id, bcrypt, none) = auth::repo::queries::password_hash_counts(&pool).await?;
    println!("argon2id={argon2id} bcrypt={bcrypt} none={none}");
    Ok(())
}

async fn run_migrate() -> Result<(), Box<dyn std::error::Error>> {
    let pool = create_command_pool(&DbConfig::from_env()?).await?;
    MIGRATOR.run(&pool).await?;
    let summary = catalog::sync::sync_catalog(&pool).await?;
    tracing::info!(
        total_permissions = summary.total_permissions,
        newly_created_roles = summary.newly_created_roles,
        "identity migrations and catalog sync applied"
    );
    Ok(())
}

async fn run_seed_admin() -> Result<(), Box<dyn std::error::Error>> {
    let pool = create_command_pool(&DbConfig::from_env()?).await?;
    let password = std::env::var("SEED_ADMIN_PASSWORD")
        .map_err(|_| ConfigError::Missing("SEED_ADMIN_PASSWORD"))?;
    let reset = std::env::var("SEED_ADMIN_RESET").is_ok_and(|v| v.trim() == "true");
    let admin_id =
        catalog::seed_admin::seed_admin(&pool, &password, reset, hash_argon2id_sync).await?;
    let _ = catalog::sync::sync_catalog(&pool).await?;
    tracing::info!(admin_id = %admin_id, "admin seed complete");
    Ok(())
}

async fn run_seed_regions(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let pool = create_command_pool(&DbConfig::from_env()?).await?;
    let file = File::open(path)?;
    let count =
        catalog::seed_regions::seed_regions_from_reader(&pool, BufReader::new(file)).await?;
    tracing::info!(rows = count, path, "regions seed complete");
    Ok(())
}

async fn run_server(cfg: IdentityConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.port;
    let pool = create_pool(&cfg.db).await?;
    let http = ServiceClient::build_http_client()?;
    let state = IdentityState::from_config(pool.clone(), cfg, http);

    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_hours(24));
        interval.tick().await;
        loop {
            interval.tick().await;
            match auth::cleanup_expired_records(&pool).await {
                Ok(removed) => tracing::info!(removed, "expired auth records cleaned"),
                Err(err) => tracing::warn!(error = %err, "auth cleanup failed"),
            }
        }
    });

    serve(build_router(state), port, "identity-service").await
}
