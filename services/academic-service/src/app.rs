use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use platform_core::change_log::with_change_log;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer, envelope_rejection,
};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::modules;
use crate::state::AcademicState;

pub fn build_router(state: AcademicState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let health = health_router(state.pool.clone());
    let rollover_timeout = state.rollover_request_timeout;
    let standard_routes = modules::router()
        .with_state(state.clone())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS),
        ))
        .layer(DefaultBodyLimit::max(DEFAULT_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let long_running_routes = modules::schedules::batch_router()
        .merge(modules::semester_rollovers::router())
        .with_state(state)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            rollover_timeout,
        ))
        .layer(DefaultBodyLimit::max(DEFAULT_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let x_request_id = http::HeaderName::from_static("x-request-id");
    let routes = standard_routes.merge(long_running_routes).merge(health);
    with_change_log(routes, audit_log)
        .layer(axum::middleware::map_response(envelope_rejection))
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(x_request_id, MakeRequestUuid))
        .layer(CatchPanicLayer::new())
}
