use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;

use inventory_service::app::build_router;
use inventory_service::config::{DEFAULT_PORT, InventoryConfig};
use inventory_service::state::InventoryState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::service_client::ServiceClient;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = InventoryConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: InventoryConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "inventory-service").await
}

async fn build_state(cfg: InventoryConfig) -> Result<InventoryState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let identity = Arc::new(HttpIdentityClient::new(
        http.clone(),
        &cfg.platform.identity_service_url,
        cfg.platform.provisioning_service_token.clone(),
        IdentityCacheConfig {
            ttl: cfg.platform.identity_cache_ttl,
            timeout: cfg.platform.identity_timeout,
            max_entries: cfg.platform.identity_cache_max_entries,
            max_concurrent: cfg.platform.identity_max_concurrent,
        },
    ));
    let audit_log = Arc::new(HttpAuditLogClient::new(
        http,
        &cfg.platform.identity_service_url,
        cfg.platform.provisioning_service_token,
        cfg.platform.identity_timeout,
    ));

    Ok(InventoryState {
        pool,
        tz: cfg.platform.school_time_zone,
        identity,
        audit_log,
    })
}
