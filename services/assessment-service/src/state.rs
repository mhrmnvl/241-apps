use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use service_kit::audit_log::AuditLogClient;
use service_kit::auth::HasIdentityPort;
use service_kit::identity::IdentityPort;
use service_kit::provisioning::HasProvisioningToken;
use sqlx::PgPool;

use crate::clients::academic_lookup::AcademicLookupPort;
use crate::clients::employee_lookup::EmployeeLookupPort;
use crate::clients::enrollment_lookup::EnrollmentLookupPort;
use crate::clients::presence_lookup::PresenceLookupPort;
use crate::clients::profile_lookup::ProfileLookupPort;
use crate::clients::student_identity::StudentIdentityPort;
use crate::config::RdmPushConfig;
use crate::modules::rdm::gateway::RdmGateway;
use crate::modules::rdm::push_lock::RdmPushLock;

#[derive(Clone)]
pub struct AssessmentState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub provisioning_token: String,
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
