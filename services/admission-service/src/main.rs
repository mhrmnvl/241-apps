use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;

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
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::state::AdmissionState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::password::PasswordHasher;
use platform_core::service_client::ServiceClient;
use platform_core::storage::HttpS3Storage;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = AdmissionConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: AdmissionConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "admission-service").await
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
            IdentityCacheConfig::from(&cfg.platform),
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
