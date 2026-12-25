use std::sync::Arc;
use std::time::Duration;

use axum::Router;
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

use crate::modules::{
    employee_positions, employees, employment_types, payroll, position_categories, positions,
};
use crate::state::EmployeeState;

pub fn build_router(state: EmployeeState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let health = health_router(state.pool.clone());
    let bulk_timeout = state.bulk_request_timeout;
    let standard_routes = Router::new()
        .merge(employment_types::router())
        .merge(position_categories::router())
        .merge(positions::router())
        .merge(employees::router())
        .merge(employees::import_export_router())
        .merge(employee_positions::router())
        .merge(payroll::router())
        .with_state(state.clone())
        .merge(health)
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS),
        ));
    let bulk_routes = Router::new()
        .merge(employees::bulk_router())
        .with_state(state)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            bulk_timeout,
        ));
    let x_request_id = http::HeaderName::from_static("x-request-id");
    let routes = standard_routes.merge(bulk_routes);
    with_change_log(routes, audit_log)
        .layer(axum::middleware::map_response(envelope_rejection))
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(x_request_id, MakeRequestUuid))
        .layer(CatchPanicLayer::new())
}
