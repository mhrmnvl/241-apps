use std::sync::Arc;

use jiff::tz::TimeZone;
use service_kit::audit_log::AuditLogClient;
use service_kit::auth::HasIdentityPort;
use service_kit::identity::IdentityPort;
use sqlx::PgPool;

#[derive(Clone)]
pub struct InventoryState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
}

impl HasIdentityPort for InventoryState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}
