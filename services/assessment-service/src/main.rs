use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use assessment_service::app::build_router;
use assessment_service::config::{AssessmentConfig, DEFAULT_PORT};
use assessment_service::platform::academic_lookup::HttpAcademicLookup;
use assessment_service::platform::enrollment_lookup::HttpEnrollmentLookup;
use assessment_service::platform::hr_lookup::HttpHrLookup;
use assessment_service::platform::presence_lookup::HttpPresenceLookup;
use assessment_service::platform::profile_lookup::HttpProfileLookup;
use assessment_service::platform::student_identity::HttpStudentIdentity;
use assessment_service::state::AssessmentState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::config::{DbConfig, PlatformConfig, optional_parsed};
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::{build_runtime, init_tracing, shutdown_signal};
use platform_core::service_client::ServiceClient;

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
    let cfg = AssessmentConfig::from_env()?;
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
    tracing::info!("assessment migrations applied");
    Ok(())
}

async fn run_server(cfg: AssessmentConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(port, "assessment-service listening");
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

async fn build_state(cfg: AssessmentConfig) -> Result<AssessmentState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http: reqwest::Client = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = cfg.platform.identity_service_url.clone();
    let client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);

    Ok(AssessmentState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        provisioning_token: token.clone(),
        principal_role_code: cfg.principal_role_code,
        bulk_request_timeout: cfg.bulk_request_timeout,
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            &id_url,
            token.clone(),
            identity_cache_config(&cfg.platform),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            &id_url,
            token,
            cfg.platform.identity_timeout,
        )),
        academic: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            cfg.academic_service_url,
        )),
        enrollments: Arc::new(HttpEnrollmentLookup::new(
            client.clone(),
            cfg.student_service_url.clone(),
        )),
        students: Arc::new(HttpStudentIdentity::new(
            client.clone(),
            cfg.student_service_url,
        )),
        hr: Arc::new(HttpHrLookup::new(client.clone(), cfg.hr_service_url)),
        profiles: Arc::new(HttpProfileLookup::with_max_entries(
            client.clone(),
            id_url,
            cfg.profile_lookup_cache_ttl,
            cfg.profile_lookup_cache_max_entries,
        )),
        presence: Arc::new(HttpPresenceLookup::new(client, cfg.presence_service_url)),
    })
}
