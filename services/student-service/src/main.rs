use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;

use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::password::PasswordHasher;
use platform_core::service_client::ServiceClient;
use student_service::app::build_router;
use student_service::config::{DEFAULT_PORT, StudentConfig};
use student_service::platform::academic_lookup::HttpAcademicLookup;
use student_service::platform::account_provisioning::HttpAccountProvisioning;
use student_service::platform::profile_lookup::HttpProfileLookup;
use student_service::platform::report_card_lookup::HttpReportCardLookup;
use student_service::state::StudentState;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = StudentConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: StudentConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "student-service").await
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
            IdentityCacheConfig::from(&cfg.platform),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            &id_url,
            token.clone(),
            cfg.upstream_timeout,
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
