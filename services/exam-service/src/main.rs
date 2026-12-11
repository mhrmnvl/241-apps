use std::net::SocketAddr;
use std::time::Duration;

use exam_service::app::build_router;
use exam_service::config::{DEFAULT_PORT, ExamConfig};
use exam_service::jobs;
use exam_service::state::ExamState;
use platform_core::config::{DbConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::middleware::{build_runtime, init_tracing, shutdown_signal};
use platform_core::service_client::ServiceClient;
use tokio::sync::watch;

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
    let cfg = ExamConfig::from_env()?;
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
    tracing::info!("exam migrations applied");
    Ok(())
}

fn start_background_jobs(
    cfg: &ExamConfig,
    state: &ExamState,
    shutdown_rx: watch::Receiver<bool>,
) -> Vec<tokio::task::JoinHandle<()>> {
    tracing::info!(
        enabled = cfg.enable_background_jobs,
        interval_secs = cfg.background_job_interval.as_secs(),
        "configured exam background jobs"
    );
    if cfg.enable_background_jobs {
        jobs::spawn_all(state.clone(), cfg.background_job_interval, shutdown_rx)
    } else {
        Vec::new()
    }
}

async fn run_server(cfg: ExamConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let pool = create_pool(&cfg.platform.db).await?;
    let state = ExamState::from_config(&cfg, pool.clone())?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let job_handles = start_background_jobs(&cfg, &state, shutdown_rx);
    tracing::info!(port, "exam-service listening");
    let serve_result = axum::serve(listener, build_router(state))
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            let _ = shutdown_tx.send(true);
        })
        .await;
    jobs::join_all(job_handles).await;
    pool.close().await;
    serve_result?;
    Ok(())
}
