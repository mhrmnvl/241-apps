use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use sqlx::PgPool;

use crate::platform::academic_lookup::AcademicLookupPort;
use crate::platform::account_provisioning::AccountProvisioningPort;
use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::report_card_lookup::ReportCardLookupPort;
use platform_core::password::PasswordHasher;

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
    pub profile_lookup: Arc<dyn ProfileLookupPort>,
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
