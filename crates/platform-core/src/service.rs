use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use sqlx::migrate::Migrator;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::config::{DbConfig, EnvReader};
use crate::db::create_command_pool;
use crate::middleware::{build_runtime, init_tracing, shutdown_signal};
use crate::service_client::ServiceClient;

pub type ServiceResult = Result<(), Box<dyn Error>>;

pub fn dispatch(
    default_port: u16,
    migrator: &Migrator,
    server: impl FnOnce() -> ServiceResult,
) -> ServiceResult {
    let args: Vec<String> = std::env::args().collect();
    dispatch_with(&args, &EnvReader::process(), default_port, migrator, server)
}

pub fn dispatch_with(
    args: &[String],
    env: &EnvReader,
    default_port: u16,
    migrator: &Migrator,
    server: impl FnOnce() -> ServiceResult,
) -> ServiceResult {
    if args.iter().any(|arg| arg == "--healthcheck") {
        let port = env.parsed("PORT", default_port)?;
        return build_runtime(1)?.block_on(run_healthcheck(port));
    }
    init_tracing();
    if args.iter().any(|arg| arg == "--migrate") {
        let db = DbConfig::from_reader(env)?;
        return build_runtime(1)?.block_on(migrate(&db, migrator));
    }
    server()
}

pub async fn run_healthcheck(port: u16) -> ServiceResult {
    let response = ServiceClient::build_http_client()?
        .get(format!("http://127.0.0.1:{port}/health"))
        .timeout(Duration::from_secs(3))
        .send()
        .await?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(format!("healthcheck failed with status {}", response.status()).into())
    }
}

pub async fn migrate(db: &DbConfig, migrator: &Migrator) -> ServiceResult {
    let pool = create_command_pool(db).await?;
    migrator.run(&pool).await?;
    tracing::info!("migrations applied");
    Ok(())
}

pub async fn serve(router: Router, port: u16, name: &'static str) -> ServiceResult {
    serve_with_jobs(router, port, name, |_shutdown| Vec::new()).await
}

pub async fn serve_with_jobs(
    router: Router,
    port: u16,
    name: &'static str,
    start_jobs: impl FnOnce(watch::Receiver<bool>) -> Vec<JoinHandle<()>>,
) -> ServiceResult {
    let listener = TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await?;
    tracing::info!(port, "{name} listening");
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let jobs = start_jobs(shutdown_rx);
    let served = axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown_signal().await;
        let _ = shutdown_tx.send(true);
    })
    .await;
    join_jobs(jobs).await;
    served?;
    Ok(())
}

async fn join_jobs(jobs: Vec<JoinHandle<()>>) {
    for job in jobs {
        if let Err(err) = job.await {
            tracing::error!(error = %err, "background job task terminated abnormally");
        }
    }
}
