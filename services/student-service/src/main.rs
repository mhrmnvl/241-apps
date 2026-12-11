use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use platform_core::config::{DbConfig, PlatformConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::{build_runtime, init_tracing, shutdown_signal};
use platform_core::service_client::ServiceClient;
use student_service::app::build_router;
use student_service::config::{DEFAULT_PORT, StudentConfig};
use student_service::platform::academic_lookup::HttpAcademicLookup;
use student_service::platform::account_provisioning::HttpAccountProvisioning;
use student_service::platform::profile_lookup::HttpProfileLookup;
use student_service::platform::report_card_lookup::HttpReportCardLookup;
use student_service::shared::password::PasswordHasher;
use student_service::state::StudentState;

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
    let cfg = StudentConfig::from_env()?;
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
    tracing::info!("student migrations applied");
    Ok(())
}

async fn run_server(cfg: StudentConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "student-service listening");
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

async fn build_state(cfg: StudentConfig) -> Result<StudentState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = cfg.platform.identity_service_url.clone();
    let service_client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);

    Ok(StudentState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        provisioning_token: cfg.platform.provisioning_service_token.clone(),
        bulk_request_timeout: cfg.bulk_request_timeout,
        password_hasher: PasswordHasher::new(cfg.password_hash_concurrency),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            &id_url,
            token.clone(),
            identity_cache_config(&cfg.platform),
        )),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            http,
            &id_url,
            token,
            cfg.upstream_timeout,
        )),
        profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
            service_client.clone(),
            id_url,
            cfg.profile_lookup_cache_ttl,
            cfg.profile_lookup_cache_max_entries,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            service_client.clone(),
            cfg.academic_service_url,
        )),
        report_card_lookup: Arc::new(HttpReportCardLookup::new(
            service_client,
            cfg.assessment_service_url,
        )),
    })
}
