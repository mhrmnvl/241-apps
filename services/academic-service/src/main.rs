use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use academic_service::app::build_router;
use academic_service::config::{AcademicConfig, DEFAULT_PORT};
use academic_service::platform::hr_lookup::HttpHrLookup;
use academic_service::platform::profile_lookup::HttpProfileLookup;
use academic_service::platform::student_lookup::HttpStudentLookup;
use academic_service::state::AcademicState;
use platform_core::config::{DbConfig, PlatformConfig, optional_parsed};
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
    let cfg = AcademicConfig::from_env()?;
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
    tracing::info!("academic migrations applied");
    Ok(())
}

async fn run_server(cfg: AcademicConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "academic-service listening");
    axum::serve(listener, build_router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

fn identity_cache_config(platform: &PlatformConfig) -> IdentityCacheConfig {
    IdentityCacheConfig {
        ttl: platform.identity_cache_ttl,
        timeout: platform.identity_timeout,
        max_entries: platform.identity_cache_max_entries,
        max_concurrent: platform.identity_max_concurrent,
    }
}

async fn build_state(cfg: AcademicConfig) -> Result<AcademicState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let normal_client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);
    let rollover_client =
        ServiceClient::new(http.clone(), token.clone(), cfg.rollover_request_timeout);

    Ok(AcademicState {
        pool,
        tz: cfg.platform.school_time_zone,
        provisioning_token: cfg.platform.provisioning_service_token.clone(),
        rollover_request_timeout: cfg.rollover_request_timeout,
        identity: Arc::new(HttpIdentityClient::new(
            http,
            &cfg.platform.identity_service_url,
            token,
            identity_cache_config(&cfg.platform),
        )),
        profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
            normal_client.clone(),
            cfg.platform.identity_service_url,
            cfg.profile_lookup_cache_ttl,
            cfg.profile_lookup_cache_max_entries,
        )),
        hr_lookup: Arc::new(HttpHrLookup::new(normal_client.clone(), cfg.hr_service_url)),
        student_lookup: Arc::new(HttpStudentLookup::new(
            normal_client,
            rollover_client,
            cfg.student_service_url,
        )),
    })
}
