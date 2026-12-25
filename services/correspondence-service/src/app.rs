use std::sync::Arc;

use axum::Router;
use platform_core::change_log::with_change_log;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, apply_standard_layers_without_body_limit, body_limit_layer,
    with_upload_limits,
};

use crate::modules::{
    categories, dashboard, incoming, lookups, me_dispositions, outgoing, settings, signers,
    templates,
};
use crate::state::CorrespondenceState;

const MAX_UPLOAD_BODY_BYTES: usize = 6 * 1024 * 1024;

pub fn build_router(state: CorrespondenceState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let health = health_router(state.pool.clone());
    let json_routes = Router::new()
        .merge(settings::router())
        .merge(signers::router())
        .merge(categories::router())
        .merge(templates::router())
        .merge(outgoing::router())
        .merge(incoming::router())
        .merge(me_dispositions::router())
        .merge(lookups::router())
        .merge(dashboard::router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let upload_routes = with_upload_limits(
        settings::upload_router()
            .merge(signers::upload_router())
            .merge(outgoing::upload_router())
            .merge(incoming::upload_router()),
        MAX_UPLOAD_BODY_BYTES,
    );
    let router = json_routes
        .merge(upload_routes)
        .with_state(state)
        .merge(health);
    apply_standard_layers_without_body_limit(with_change_log(router, audit_log))
}
