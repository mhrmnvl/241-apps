use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use sqlx::PgPool;

use crate::clients::academic_lookup::AcademicLookupPort;
use crate::clients::account_provisioning::AccountProvisioningPort;
use crate::clients::report_card_lookup::ReportCardLookupPort;
use platform_core::password::PasswordHasher;
use platform_core::profiles::{FullProfile, ProfileLookup};

#[derive(Clone)]
pub struct StudentState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub provisioning_token: String,
    pub bulk_request_timeout: Duration,
    pub password_hasher: PasswordHasher,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub account_provisioning: Arc<dyn AccountProvisioningPort>,
    pub profile_lookup: Arc<dyn ProfileLookup<FullProfile>>,
    pub academic_lookup: Arc<dyn AcademicLookupPort>,
    pub report_card_lookup: Arc<dyn ReportCardLookupPort>,
}

impl HasIdentityPort for StudentState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for StudentState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
