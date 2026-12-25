use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;

use employee_service::app::build_router;
use employee_service::config::{DEFAULT_PORT, EmployeeConfig};
use employee_service::platform::academic_lookup::HttpAcademicLookup;
use employee_service::platform::account_provisioning::HttpAccountProvisioning;
use employee_service::platform::presence_lookup::HttpPresenceLookup;
use employee_service::platform::profile_lookup::HttpProfileLookup;
use employee_service::state::EmployeeState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::password::PasswordHasher;
use platform_core::service_client::ServiceClient;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = EmployeeConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: EmployeeConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "employee-service").await
}

async fn build_state(cfg: EmployeeConfig) -> Result<EmployeeState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = &cfg.platform.identity_service_url;
    let service_client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);

    Ok(EmployeeState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        provisioning_token: token.clone(),
        bulk_request_timeout: cfg.bulk_request_timeout,
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            id_url,
            token.clone(),
            IdentityCacheConfig::from(&cfg.platform),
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
