use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use sqlx::PgPool;

use crate::config::RdmPushConfig;
use crate::modules::rdm::gateway::RdmGateway;
use crate::modules::rdm::push_lock::RdmPushLock;
use crate::platform::academic_lookup::AcademicLookupPort;
use crate::platform::employee_lookup::EmployeeLookupPort;
use crate::platform::enrollment_lookup::EnrollmentLookupPort;
use crate::platform::presence_lookup::PresenceLookupPort;
use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::student_identity::StudentIdentityPort;

#[derive(Clone)]
pub struct AssessmentState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub provisioning_token: String,
    pub principal_role_code: Option<String>,
    pub bulk_request_timeout: Duration,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub academic: Arc<dyn AcademicLookupPort>,
    pub enrollments: Arc<dyn EnrollmentLookupPort>,
    pub students: Arc<dyn StudentIdentityPort>,
    pub employee: Arc<dyn EmployeeLookupPort>,
    pub profiles: Arc<dyn ProfileLookupPort>,
    pub presence: Arc<dyn PresenceLookupPort>,
    pub rdm_config: RdmPushConfig,
    pub rdm_gateway: Arc<dyn RdmGateway>,
    pub rdm_push_lock: Arc<dyn RdmPushLock>,
}

impl HasIdentityPort for AssessmentState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for AssessmentState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
