use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use hr_service::config::{DEFAULT_PORT, HrConfig};
use hr_service::platform::academic_lookup::HttpAcademicLookup;
use hr_service::platform::account_provisioning::HttpAccountProvisioning;
use hr_service::platform::presence_lookup::HttpPresenceLookup;
use hr_service::platform::profile_lookup::HttpProfileLookup;
use hr_service::shared::password::PasswordHasher;
use hr_service::state::HrState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::config::{DbConfig, PlatformConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::health::health_router;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::{
    apply_standard_layers, build_runtime, init_tracing, shutdown_signal,
};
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
    let cfg = HrConfig::from_env()?;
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
    tracing::info!("hr migrations applied");
    Ok(())
}

async fn run_server(cfg: HrConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "hr-service listening");
    let router = apply_standard_layers(health_router(state.pool));
    axum::serve(listener, router)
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

async fn build_state(cfg: HrConfig) -> Result<HrState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = &cfg.platform.identity_service_url;
    let service_client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);

    Ok(HrState {
        pool,
        tz: cfg.platform.school_time_zone,
        provisioning_token: token.clone(),
        bulk_request_timeout: cfg.bulk_request_timeout,
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            id_url,
            token.clone(),
            identity_cache_config(&cfg.platform),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            id_url,
            token.clone(),
            cfg.platform.identity_timeout,
        )),
        password_hasher: Arc::new(PasswordHasher::new(cfg.password_hash_concurrency)),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            http,
            id_url.clone(),
            token,
            cfg.upstream_timeout,
        )),
        profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
            service_client.clone(),
            id_url.clone(),
            cfg.profile_cache_ttl,
            cfg.profile_cache_max_entries,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            service_client.clone(),
            cfg.academic_service_url,
        )),
        presence_lookup: Arc::new(HttpPresenceLookup::new(
            service_client,
            cfg.presence_service_url,
        )),
    })
}
