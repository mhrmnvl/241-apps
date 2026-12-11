use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::config::{AdmissionConfig, DEFAULT_PORT};
use admission_service::platform::account_provisioning::{
    AccountProvisioningPort, HttpAccountProvisioning,
};
use admission_service::platform::reference_lookup::{HttpReferenceLookup, ReferenceLookupPort};
use admission_service::platform::region_lookup::{HttpRegionLookup, RegionLookupPort};
use admission_service::platform::student_enrollment::{
    HttpStudentEnrollment, StudentEnrollmentPort,
};
use admission_service::shared::password::PasswordHasher;
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::state::AdmissionState;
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
    let cfg = AdmissionConfig::from_env()?;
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
    tracing::info!("admission migrations applied");
    Ok(())
}

async fn run_server(cfg: AdmissionConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "admission-service listening");
    axum::serve(
        listener,
        build_router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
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

struct PlatformPorts {
    account_provisioning: Arc<dyn AccountProvisioningPort>,
    reference_lookup: Arc<dyn ReferenceLookupPort>,
    region_lookup: Arc<dyn RegionLookupPort>,
    student_enrollment: Arc<dyn StudentEnrollmentPort>,
}

fn build_platform_ports(http: reqwest::Client, cfg: &AdmissionConfig) -> PlatformPorts {
    let token = &cfg.platform.provisioning_service_token;
    let id_url = &cfg.platform.identity_service_url;
    let client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);
    PlatformPorts {
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            http.clone(),
            id_url,
            token,
            cfg.upstream_timeout,
        )),
        reference_lookup: Arc::new(HttpReferenceLookup::new(
            client.clone(),
            &cfg.academic_service_url,
            id_url,
        )),
        region_lookup: Arc::new(HttpRegionLookup::new(client, id_url)),
        student_enrollment: Arc::new(HttpStudentEnrollment::new(
            http,
            cfg.student_service_url.clone(),
            cfg.upstream_timeout,
        )),
    }
}

async fn build_state(cfg: AdmissionConfig) -> Result<AdmissionState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let ports = build_platform_ports(http.clone(), &cfg);
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = cfg.platform.identity_service_url.clone();

    Ok(AdmissionState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        bulk_request_timeout: cfg.bulk_request_timeout,
        provisioning_token: token.clone(),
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
        storage: Arc::new(HttpS3Storage::new(http, cfg.storage, cfg.storage_timeout)),
        account_provisioning: ports.account_provisioning,
        reference_lookup: ports.reference_lookup,
        region_lookup: ports.region_lookup,
        student_enrollment: ports.student_enrollment,
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(
            cfg.register_rate_limit_window,
            cfg.register_rate_limit_per_min,
            cfg.trust_proxy,
        ),
    })
}
