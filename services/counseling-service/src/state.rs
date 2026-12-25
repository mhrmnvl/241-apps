use std::sync::Arc;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use platform_core::storage::ObjectStoragePort;
use sqlx::PgPool;

use crate::clients::academic_lookup::AcademicLookupPort;
use crate::clients::employee_lookup::EmployeeLookupPort;
use crate::clients::profile_lookup::ProfileLookupPort;
use crate::clients::student_lookup::StudentLookupPort;

#[derive(Clone)]
pub struct CounselingState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub provisioning_token: String,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub storage: Arc<dyn ObjectStoragePort>,
    pub student_lookup: Arc<dyn StudentLookupPort>,
    pub academic_lookup: Arc<dyn AcademicLookupPort>,
    pub employee_lookup: Arc<dyn EmployeeLookupPort>,
    pub profile_lookup: Arc<dyn ProfileLookupPort>,
}

impl HasIdentityPort for CounselingState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for CounselingState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
