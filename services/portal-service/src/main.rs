use std::net::SocketAddr;
use std::time::Duration;

use jiff::Timestamp;
use platform_core::config::{DbConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::error::AppError;
use platform_core::middleware::{build_runtime, init_tracing, shutdown_signal};
use platform_core::service_client::ServiceClient;
use portal_service::app::build_router;
use portal_service::config::{DEFAULT_PORT, PortalConfig};
use portal_service::modules::{agenda, gallery, posts};
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::PortalState;
use sqlx::PgPool;
use tokio::sync::watch;
use tokio::time::MissedTickBehavior;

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
    let cfg = PortalConfig::from_env()?;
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
    tracing::info!("portal migrations applied");
    Ok(())
}

async fn run_server(cfg: PortalConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = PortalState::from_config(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let scheduler_handle = tokio::spawn(run_scheduled_normalizer(
        state.pool.clone(),
        state.public_cache.clone(),
        shutdown_rx,
    ));
    tracing::info!(port, "portal-service listening");
    let serve_result = axum::serve(listener, build_router(state))
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            let _ = shutdown_tx.send(true);
        })
        .await;
    let _ = scheduler_handle.await;
    serve_result?;
    Ok(())
}

async fn run_scheduled_normalizer(
    pool: PgPool,
    public_cache: PublicCache,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    let mut ticker = tokio::time::interval(Duration::from_secs(60));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        if *shutdown_rx.borrow() {
            break;
        }
        tokio::select! {
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
            }
            _ = ticker.tick() => {
                normalize_tick(&pool, &public_cache).await;
            }
        }
    }
}

fn collect_normalized(target: &str, res: Result<u64, AppError>) -> u64 {
    match res {
        Ok(count) => count,
        Err(err) => {
            tracing::warn!(target, error = %err, "gagal menormalisasi jadwal terbit");
            0
        }
    }
}

async fn normalize_tick(pool: &PgPool, public_cache: &PublicCache) {
    let now = Timestamp::now();
    let updated = collect_normalized("post", posts::normalize_due_scheduled(pool, now).await)
        .saturating_add(collect_normalized(
            "agenda",
            agenda::normalize_due_scheduled(pool, now).await,
        ))
        .saturating_add(collect_normalized(
            "galeri",
            gallery::normalize_due_scheduled(pool, now).await,
        ));
    if updated > 0 {
        public_cache.invalidate().await;
        tracing::info!(updated, "normalisasi jadwal terbit portal selesai");
    }
}
