pub(crate) mod categories;
pub(crate) mod conditions;
pub(crate) mod funding_sources;
pub(crate) mod locations;
pub(crate) mod metadata;
pub(crate) mod statuses;

use axum::Router;
use platform_core::audit_log::audit;
use platform_core::middleware::{DEFAULT_BODY_LIMIT_BYTES, body_limit_layer};
use uuid::Uuid;

use crate::state::InventoryState;

pub(crate) fn router() -> Router<InventoryState> {
    Router::new()
        .merge(metadata::router())
        .merge(categories::router())
        .merge(locations::router())
        .merge(conditions::router())
        .merge(statuses::router())
        .merge(funding_sources::router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
}

pub(super) async fn write_ref_audit(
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
