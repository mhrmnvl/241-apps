use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use finance_service::app::build_router;
use finance_service::config::{DEFAULT_PORT, FinanceConfig};
use finance_service::platform::academic_lookup::HttpAcademicLookup;
use finance_service::platform::admission_lookup::HttpAdmissionLookup;
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::{HttpIdentityLookup, IdentityLookupPort};
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::HttpStudentLookup;
use finance_service::state::FinanceState;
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
    let cfg = FinanceConfig::from_env()?;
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
    tracing::info!("finance migrations applied");
    Ok(())
}

async fn run_server(cfg: FinanceConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "finance-service listening");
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

async fn build_state(cfg: FinanceConfig) -> Result<FinanceState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = cfg.platform.identity_service_url.clone();
    let client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);
    let identity_lookup: Arc<dyn IdentityLookupPort> =
        Arc::new(HttpIdentityLookup::new(client.clone(), id_url.clone()));

    Ok(FinanceState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        bulk_request_timeout: cfg.bulk_request_timeout,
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
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            cfg.academic_service_url,
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            client.clone(),
            cfg.student_service_url,
            Arc::clone(&identity_lookup),
        )),
        identity_lookup,
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), cfg.hr_service_url)),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(
            client.clone(),
            cfg.admission_service_url.clone(),
        )),
        admission_payments: Arc::new(HttpAdmissionPayments::new(
            client,
            cfg.admission_service_url,
        )),
    })
}
