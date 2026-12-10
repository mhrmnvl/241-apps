use std::sync::Arc;
use std::time::Duration;

use chrono_tz::Tz;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AssessmentState {
    pub pool: PgPool,
    pub tz: Tz,
    pub provisioning_token: String,
    pub principal_role_code: Option<String>,
    pub bulk_request_timeout: Duration,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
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
