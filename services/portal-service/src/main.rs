use platform_core::service::{dispatch, serve_until};
use sqlx::migrate::Migrator;
use std::time::Duration;

use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::middleware::{build_runtime, shutdown_signal};
use portal_service::app::build_router;
use portal_service::config::{DEFAULT_PORT, PortalConfig};
use portal_service::modules::{agenda, gallery, posts};
use portal_service::shared::public_cache::PublicCache;
use portal_service::state::PortalState;
use sqlx::PgPool;
use tokio::sync::watch;
use tokio::time::MissedTickBehavior;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = PortalConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: PortalConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = PortalState::from_config(cfg).await?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let scheduler_handle = tokio::spawn(run_scheduled_normalizer(
        state.pool.clone(),
        state.public_cache.clone(),
        shutdown_rx,
    ));
    let serve_result = serve_until(build_router(state), port, "portal-service", async move {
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
