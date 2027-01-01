use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use service_kit::change_log::with_change_log;
use service_kit::health::health_router;
use service_kit::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer, with_request_log,
};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::timeout::TimeoutLayer;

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
        .merge(modules::academic_year_setups::router())
        .with_state(state)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            rollover_timeout,
        ))
        .layer(DefaultBodyLimit::max(DEFAULT_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let routes = standard_routes.merge(long_running_routes).merge(health);
    with_request_log(with_change_log(routes, audit_log)).layer(CatchPanicLayer::new())
}
