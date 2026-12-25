use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;
use std::time::Duration;

use counseling_service::app::build_router;
use counseling_service::clients::academic_lookup::HttpAcademicLookup;
use counseling_service::clients::employee_lookup::HttpEmployeeLookup;
use counseling_service::clients::profile_lookup::HttpProfileLookup;
use counseling_service::clients::student_lookup::HttpStudentLookup;
use counseling_service::config::{CounselingConfig, DEFAULT_PORT};
use counseling_service::state::CounselingState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::service_client::ServiceClient;
use platform_core::storage::HttpS3Storage;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = CounselingConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: CounselingConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "counseling-service").await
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
            IdentityCacheConfig::from(&cfg.platform),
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
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            service_client.clone(),
            cfg.employee_service_url,
        )),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            service_client,
            cfg.platform.identity_service_url,
            Duration::from_secs(60),
        )),
    })
}
