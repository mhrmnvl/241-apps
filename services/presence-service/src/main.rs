use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;

use platform_core::audit_log::HttpAuditLogClient;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::profiles::{NameProfile, ProfileBatchClient};
use platform_core::service_client::ServiceClient;
use presence_service::app::build_router;
use presence_service::clients::school_calendar::HttpSchoolCalendar;
use presence_service::config::{DEFAULT_PORT, PresenceConfig};
use presence_service::shared::clock::SystemClock;
use presence_service::state::PresenceState;
use service_clients::REFERENCE_TTL;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let cfg = PresenceConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_server(cfg: PresenceConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "presence-service").await
}

async fn build_state(cfg: PresenceConfig) -> Result<PresenceState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let id_url = &cfg.platform.identity_service_url;
    let service_client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);

    Ok(PresenceState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        provisioning_token: token.clone(),
        bulk_request_timeout: cfg.bulk_request_timeout,
        cookie_secure: cfg.cookie_secure,
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            id_url,
            token.clone(),
            IdentityCacheConfig::from(&cfg.platform),
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            id_url,
            token,
            cfg.platform.identity_timeout,
        )),
        profile_lookup: Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            service_client.clone(),
            id_url.clone(),
            cfg.profile_cache_ttl,
            cfg.profile_cache_max_entries,
        )),
        school_calendar: Arc::new(HttpSchoolCalendar::new(
            service_client,
            cfg.academic_service_url,
            REFERENCE_TTL,
        )),
        clock: Arc::new(SystemClock),
    })
}
