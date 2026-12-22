use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use platform_core::storage::ObjectStoragePort;
use sqlx::PgPool;

use crate::platform::account_provisioning::AccountProvisioningPort;
use crate::platform::reference_lookup::ReferenceLookupPort;
use crate::platform::region_lookup::RegionLookupPort;
use crate::platform::student_enrollment::StudentEnrollmentPort;
use crate::shared::rate_limit::RegisterRateLimiter;
use platform_core::password::PasswordHasher;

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
