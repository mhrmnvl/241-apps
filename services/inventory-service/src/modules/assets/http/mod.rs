pub(crate) mod asset_handlers;
pub(crate) mod unit_handlers;

use axum::Router;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::middleware::{DEFAULT_BODY_LIMIT_BYTES, body_limit_layer};
use uuid::Uuid;

use crate::state::InventoryState;

pub(crate) fn router() -> Router<InventoryState> {
    Router::new()
        .merge(asset_handlers::router())
        .merge(unit_handlers::router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
}

pub(super) async fn write_asset_audit(
    state: &InventoryState,
    user_id: String,
    action: &str,
    resource: &str,
    resource_id: Uuid,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(user_id),
            action: action.to_owned(),
            resource: resource.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: None,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
