use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use counseling_service::app::build_router;
use counseling_service::config::CounselingConfig;
use counseling_service::platform::academic_lookup::HttpAcademicLookup;
use counseling_service::platform::hr_lookup::HttpHrLookup;
use counseling_service::platform::profile_lookup::HttpProfileLookup;
use counseling_service::platform::student_lookup::HttpStudentLookup;
use counseling_service::state::CounselingState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::config::{DbConfig, PlatformConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::{build_runtime, init_tracing, shutdown_signal};
use platform_core::service_client::ServiceClient;
use platform_core::storage::HttpS3Storage;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--healthcheck") {
        let port = optional_parsed("PORT", 4500u16)?;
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
    let cfg = CounselingConfig::from_env()?;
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
    tracing::info!("counseling migrations applied");
    Ok(())
}

async fn run_server(cfg: CounselingConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "counseling-service listening");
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

async fn build_state(cfg: CounselingConfig) -> Result<CounselingState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = &cfg.platform.identity_service_url;
    let service_client = ServiceClient::new(http.clone(), token.clone(), Duration::from_secs(10));

    Ok(CounselingState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        provisioning_token: cfg.platform.provisioning_service_token.clone(),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            id_url,
            token.clone(),
            identity_cache_config(&cfg.platform),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            id_url,
            token,
            cfg.platform.identity_timeout,
        )),
        storage: Arc::new(HttpS3Storage::new(
            http,
            cfg.storage,
            Duration::from_secs(15),
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            service_client.clone(),
            cfg.student_service_url,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            service_client.clone(),
            cfg.academic_service_url,
        )),
        hr_lookup: Arc::new(HttpHrLookup::new(
            service_client.clone(),
            cfg.hr_service_url,
        )),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            service_client,
            cfg.platform.identity_service_url,
            Duration::from_secs(60),
        )),
    })
}
