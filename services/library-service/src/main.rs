use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use library_service::app::build_router;
use library_service::config::LibraryConfig;
use library_service::platform::academic_lookup::HttpAcademicLookup;
use library_service::platform::employee_lookup::HttpEmployeeLookup;
use library_service::platform::profile_lookup::HttpProfileLookup;
use library_service::platform::student_lookup::HttpStudentLookup;
use library_service::state::LibraryState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::config::{DbConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::{build_runtime, init_tracing, shutdown_signal};
use platform_core::service_client::ServiceClient;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--healthcheck") {
        let port = optional_parsed("PORT", 4300u16)?;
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
    let cfg = LibraryConfig::from_env()?;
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
    tracing::info!("library migrations applied");
    Ok(())
}

async fn run_server(cfg: LibraryConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "library-service listening");
    axum::serve(listener, build_router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn build_state(cfg: LibraryConfig) -> Result<LibraryState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let service_client = ServiceClient::new(
        http.clone(),
        cfg.platform.provisioning_service_token.clone(),
        Duration::from_secs(10),
    );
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
        cfg.platform.provisioning_service_token.clone(),
        cfg.platform.identity_timeout,
    ));

    Ok(LibraryState {
        pool,
        tz: cfg.platform.school_time_zone,
        provisioning_token: cfg.platform.provisioning_service_token,
        identity,
        audit_log,
        student_lookup: Arc::new(HttpStudentLookup::new(
            service_client.clone(),
            cfg.student_service_url,
        )),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            service_client.clone(),
            cfg.hr_service_url,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            service_client.clone(),
            cfg.academic_service_url,
        )),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            service_client,
            cfg.platform.identity_service_url,
            Duration::from_secs(60),
        )),
    })
}
