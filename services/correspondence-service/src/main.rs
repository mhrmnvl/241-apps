use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;
use std::time::Duration;

use correspondence_service::app::build_router;
use correspondence_service::config::{CorrespondenceConfig, DEFAULT_PORT};
use correspondence_service::platform::academic_lookup::HttpAcademicLookup;
use correspondence_service::platform::employee_lookup::HttpEmployeeLookup;
use correspondence_service::platform::identity_lookup::HttpIdentityLookup;
use correspondence_service::platform::student_lookup::HttpStudentLookup;
use correspondence_service::state::CorrespondenceState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::service_client::ServiceClient;
use platform_core::storage::HttpS3Storage;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = CorrespondenceConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: CorrespondenceConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "correspondence-service").await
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
            IdentityCacheConfig::from(&cfg.platform),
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
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            lookup_client.clone(),
            cfg.employee_service_url,
            cache_ttl,
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            lookup_client,
            cfg.student_service_url,
            cache_ttl,
        )),
    })
}
