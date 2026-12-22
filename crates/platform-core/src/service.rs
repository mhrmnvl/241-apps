use std::error::Error;
use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use sqlx::migrate::Migrator;

use crate::config::{DbConfig, EnvReader};
use crate::db::create_pool;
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
    let pool = create_pool(db).await?;
    migrator.run(&pool).await?;
    tracing::info!("migrations applied");
    Ok(())
}

pub async fn serve(router: Router, port: u16, name: &'static str) -> ServiceResult {
    serve_until(router, port, name, shutdown_signal()).await
}

pub async fn serve_until(
    router: Router,
    port: u16,
    name: &'static str,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> ServiceResult {
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "{name} listening");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown)
    .await?;
    Ok(())
}
