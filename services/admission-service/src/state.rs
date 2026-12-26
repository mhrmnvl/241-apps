use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use service_kit::audit_log::AuditLogClient;
use service_kit::auth::HasIdentityPort;
use service_kit::identity::IdentityPort;
use service_kit::provisioning::HasProvisioningToken;
use service_kit::storage::ObjectStoragePort;
use sqlx::PgPool;

use crate::clients::account_provisioning::AccountProvisioningPort;
use crate::clients::reference_lookup::ReferenceLookupPort;
use crate::clients::region_lookup::RegionLookupPort;
use crate::clients::student_enrollment::StudentEnrollmentPort;
use crate::shared::rate_limit::RegisterRateLimiter;
use service_kit::password::PasswordHasher;

#[derive(Clone)]
pub struct AdmissionState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub bulk_request_timeout: Duration,
    pub provisioning_token: String,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub storage: Arc<dyn ObjectStoragePort>,
    pub account_provisioning: Arc<dyn AccountProvisioningPort>,
    pub reference_lookup: Arc<dyn ReferenceLookupPort>,
    pub region_lookup: Arc<dyn RegionLookupPort>,
    pub student_enrollment: Arc<dyn StudentEnrollmentPort>,
    pub password_hasher: PasswordHasher,
    pub register_rate_limiter: RegisterRateLimiter,
}

impl HasIdentityPort for AdmissionState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for AdmissionState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
