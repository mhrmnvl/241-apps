use std::sync::Arc;

use axum::Router;
use platform_core::change_log::with_change_log;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, apply_standard_layers_without_body_limit, body_limit_layer,
};

use crate::modules::{approvals, assets, circulation, dashboard, reference_data};
use crate::state::InventoryState;

pub fn build_router(state: InventoryState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let health =
        health_router(state.pool.clone()).layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let router = Router::<InventoryState>::new()
        .merge(reference_data::router())
        .merge(assets::router())
        .merge(circulation::router())
        .merge(approvals::router())
        .merge(dashboard::router())
        .with_state(state)
        .merge(health);
    apply_standard_layers_without_body_limit(with_change_log(router, audit_log))
}
