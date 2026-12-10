use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use inventory_service::app::build_router;
use inventory_service::config::{DEFAULT_PORT, InventoryConfig};
use inventory_service::state::InventoryState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::config::{DbConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::{build_runtime, init_tracing, shutdown_signal};
use platform_core::service_client::ServiceClient;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--healthcheck") {
        let port = optional_parsed("PORT", DEFAULT_PORT)?;
        let rt = build_runtime(1)?;
        return rt.block_on(run_healthcheck(port));
    }

    if args.iter().any(|arg| arg == "--migrate") {
        init_tracing();
        let db = DbConfig::from_env()?;
        let rt = build_runtime(1)?;
        return rt.block_on(run_migrations(&db));
    }

    init_tracing();
    let cfg = InventoryConfig::from_env()?;
    let rt = build_runtime(cfg.platform.tokio_worker_threads)?;
    rt.block_on(run_server(cfg))
}

async fn run_healthcheck(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let client = ServiceClient::build_http_client()?;
    let resp = client
        .get(format!("http://127.0.0.1:{port}/health"))
        .timeout(Duration::from_secs(3))
        .send()
        .await?;
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(format!("healthcheck failed with status {}", resp.status()).into())
    }
}

async fn run_migrations(db: &DbConfig) -> Result<(), Box<dyn std::error::Error>> {
    let pool = create_pool(db).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("inventory migrations applied");
    Ok(())
}

async fn run_server(cfg: InventoryConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "inventory-service listening");
    axum::serve(listener, build_router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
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
