use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use correspondence_service::app::build_router;
use correspondence_service::config::{CorrespondenceConfig, DEFAULT_PORT};
use correspondence_service::platform::academic_lookup::HttpAcademicLookup;
use correspondence_service::platform::hr_lookup::HttpHrLookup;
use correspondence_service::platform::identity_lookup::HttpIdentityLookup;
use correspondence_service::platform::student_lookup::HttpStudentLookup;
use correspondence_service::state::CorrespondenceState;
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
    let cfg = CorrespondenceConfig::from_env()?;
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
    tracing::info!("correspondence migrations applied");
    Ok(())
}

async fn run_server(cfg: CorrespondenceConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "correspondence-service listening");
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

async fn build_state(
    cfg: CorrespondenceConfig,
) -> Result<CorrespondenceState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = cfg.platform.identity_service_url.clone();
    let lookup_client = ServiceClient::new(http.clone(), token.clone(), cfg.lookup_timeout);
    let cache_ttl = cfg.lookup_cache_ttl;

    Ok(CorrespondenceState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        provisioning_token: cfg.platform.provisioning_service_token.clone(),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            &id_url,
            token.clone(),
            identity_cache_config(&cfg.platform),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            &id_url,
            token,
            cfg.platform.identity_timeout,
        )),
        storage: Arc::new(HttpS3Storage::new(
            http,
            cfg.storage,
            Duration::from_secs(15),
        )),
        identity_lookup: Arc::new(HttpIdentityLookup::new(
            lookup_client.clone(),
            id_url,
            cache_ttl,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            lookup_client.clone(),
            cfg.academic_service_url,
            cache_ttl,
        )),
        hr_lookup: Arc::new(HttpHrLookup::new(
            lookup_client.clone(),
            cfg.hr_service_url,
            cache_ttl,
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            lookup_client,
            cfg.student_service_url,
            cache_ttl,
        )),
    })
}
