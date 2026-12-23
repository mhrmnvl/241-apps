use exam_service::app::build_router;
use exam_service::config::{DEFAULT_PORT, ExamConfig};
use exam_service::jobs;
use exam_service::state::ExamState;
use platform_core::db::create_pool;
use platform_core::middleware::build_runtime;
use platform_core::service::{dispatch, serve_with_jobs};
use sqlx::migrate::Migrator;
use tokio::sync::watch;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = ExamConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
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
    let router = build_router(state.clone());
    let served = serve_with_jobs(router, port, "exam-service", |shutdown_rx| {
        start_background_jobs(&cfg, &state, shutdown_rx)
    })
    .await;
    pool.close().await;
    served
}
