pub(crate) mod approval_handlers;
pub(crate) mod workflow_handlers;

use axum::Router;
use platform_core::audit_log::audit;
use platform_core::middleware::{DEFAULT_BODY_LIMIT_BYTES, body_limit_layer};
use uuid::Uuid;

use crate::state::InventoryState;

pub(crate) fn router() -> Router<InventoryState> {
    Router::new()
        .merge(workflow_handlers::router())
        .merge(approval_handlers::router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
}

pub(super) async fn write_approval_audit(
    state: &InventoryState,
    user_id: String,
    action: &str,
    resource_id: Uuid,
) {
    audit(
        state.audit_log.as_ref(),
        Some(user_id),
        action,
        Some(resource_id.to_string()),
        None,
    )
    .await;
}
