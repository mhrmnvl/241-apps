use std::sync::Arc;

use axum::Router;
use platform_core::change_log::with_change_log;
use platform_core::health::health_router;
use platform_core::middleware::apply_standard_layers;

use crate::modules::{catalog, circulation, clearance, dashboard, me_library, policy, references};
use crate::state::LibraryState;

pub fn build_router(state: LibraryState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let health = health_router(state.pool.clone());
    let router = Router::new()
        .merge(catalog::router())
        .merge(policy::router())
        .merge(circulation::router())
        .merge(clearance::router())
        .merge(references::router())
        .merge(me_library::router())
        .merge(dashboard::router())
        .with_state(state)
        .merge(health);
    apply_standard_layers(with_change_log(router, audit_log))
}
