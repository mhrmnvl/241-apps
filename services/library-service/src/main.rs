use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;
use std::time::Duration;

use library_service::app::build_router;
use library_service::clients::academic_lookup::HttpAcademicLookup;
use library_service::clients::employee_lookup::HttpEmployeeLookup;
use library_service::clients::profile_lookup::HttpProfileLookup;
use library_service::clients::student_lookup::HttpStudentLookup;
use library_service::config::{DEFAULT_PORT, LibraryConfig};
use library_service::state::LibraryState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::service_client::ServiceClient;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = LibraryConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: LibraryConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "library-service").await
}

async fn build_state(cfg: LibraryConfig) -> Result<LibraryState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let service_client = ServiceClient::new(
        http.clone(),
        cfg.platform.provisioning_service_token.clone(),
        Duration::from_secs(10),
    );
    let identity = Arc::new(HttpIdentityClient::new(
        http.clone(),
        &cfg.platform.identity_service_url,
        cfg.platform.provisioning_service_token.clone(),
        IdentityCacheConfig {
            ttl: cfg.platform.identity_cache_ttl,
            timeout: cfg.platform.identity_timeout,
            max_entries: cfg.platform.identity_cache_max_entries,
            max_concurrent: cfg.platform.identity_max_concurrent,
        },
    ));
    let audit_log = Arc::new(HttpAuditLogClient::new(
        http,
        &cfg.platform.identity_service_url,
        cfg.platform.provisioning_service_token.clone(),
        cfg.platform.identity_timeout,
    ));

    Ok(LibraryState {
        pool,
        tz: cfg.platform.school_time_zone,
        provisioning_token: cfg.platform.provisioning_service_token,
        identity,
        audit_log,
        student_lookup: Arc::new(HttpStudentLookup::new(
            service_client.clone(),
            cfg.student_service_url,
        )),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            service_client.clone(),
            cfg.employee_service_url,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            service_client.clone(),
            cfg.academic_service_url,
        )),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            service_client,
            cfg.platform.identity_service_url,
            Duration::from_secs(60),
        )),
    })
}
