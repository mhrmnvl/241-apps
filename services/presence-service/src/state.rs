use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use service_kit::audit_log::AuditLogClient;
use service_kit::auth::HasIdentityPort;
use service_kit::identity::IdentityPort;
use service_kit::provisioning::HasProvisioningToken;
use sqlx::PgPool;

use crate::clients::school_calendar::SchoolCalendarPort;
use crate::shared::clock::ClockPort;
use service_kit::profiles::{NameProfile, ProfileLookup};

#[derive(Clone)]
pub struct PresenceState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub provisioning_token: String,
    pub bulk_request_timeout: Duration,
    pub cookie_secure: bool,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub profile_lookup: Arc<dyn ProfileLookup<NameProfile>>,
    pub school_calendar: Arc<dyn SchoolCalendarPort>,
    pub clock: Arc<dyn ClockPort>,
}

impl HasIdentityPort for PresenceState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for PresenceState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
