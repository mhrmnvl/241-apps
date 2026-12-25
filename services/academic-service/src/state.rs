use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use sqlx::PgPool;

use crate::platform::employee_lookup::EmployeeLookupPort;
use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::student_lookup::StudentLookupPort;

#[derive(Clone)]
pub struct AcademicState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub provisioning_token: String,
    pub rollover_request_timeout: Duration,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub profile_lookup: Arc<dyn ProfileLookupPort>,
    pub employee_lookup: Arc<dyn EmployeeLookupPort>,
    pub student_lookup: Arc<dyn StudentLookupPort>,
}

impl HasIdentityPort for AcademicState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for AcademicState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
