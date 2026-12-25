use std::sync::Arc;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use platform_core::storage::ObjectStoragePort;
use sqlx::PgPool;

use crate::platform::academic_lookup::AcademicLookupPort;
use crate::platform::employee_lookup::EmployeeLookupPort;
use crate::platform::identity_lookup::IdentityLookupPort;
use crate::platform::student_lookup::StudentLookupPort;

#[derive(Clone)]
pub struct CorrespondenceState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub provisioning_token: String,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub storage: Arc<dyn ObjectStoragePort>,
    pub identity_lookup: Arc<dyn IdentityLookupPort>,
    pub academic_lookup: Arc<dyn AcademicLookupPort>,
    pub employee_lookup: Arc<dyn EmployeeLookupPort>,
    pub student_lookup: Arc<dyn StudentLookupPort>,
}

impl HasIdentityPort for CorrespondenceState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for CorrespondenceState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
