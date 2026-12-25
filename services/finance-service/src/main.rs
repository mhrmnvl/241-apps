use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;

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
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::service_client::ServiceClient;
use platform_core::storage::HttpS3Storage;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = FinanceConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: FinanceConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "finance-service").await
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
            IdentityCacheConfig::from(&cfg.platform),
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
        payroll_runs: Arc::new(HttpPayrollRuns::new(
            client.clone(),
            cfg.employee_service_url,
        )),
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
