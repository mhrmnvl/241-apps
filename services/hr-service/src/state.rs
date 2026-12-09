use std::sync::Arc;
use std::time::Duration;

use chrono_tz::Tz;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use sqlx::PgPool;

use crate::shared::password::PasswordHasher;

#[derive(Clone)]
pub struct HrState {
    pub pool: PgPool,
    pub tz: Tz,
    pub provisioning_token: String,
    pub bulk_request_timeout: Duration,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub password_hasher: Arc<PasswordHasher>,
}

impl HasIdentityPort for HrState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

impl HasProvisioningToken for HrState {
    fn provisioning_token(&self) -> &str {
        &self.provisioning_token
    }
}
