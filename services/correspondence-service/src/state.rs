use std::sync::Arc;

use jiff::tz::TimeZone;
use service_kit::audit_log::AuditLogClient;
use service_kit::auth::HasIdentityPort;
use service_kit::identity::IdentityPort;
use service_kit::provisioning::HasProvisioningToken;
use service_kit::storage::ObjectStoragePort;
use sqlx::PgPool;

use crate::clients::academic_lookup::AcademicLookupPort;
use crate::clients::employee_lookup::EmployeeLookupPort;
use crate::clients::identity_lookup::IdentityLookupPort;
use crate::clients::student_lookup::StudentLookupPort;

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
