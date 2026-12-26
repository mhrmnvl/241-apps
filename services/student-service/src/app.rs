use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use service_kit::change_log::with_change_log;
use service_kit::health::health_router;
use service_kit::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer, with_request_log,
    with_upload_limits,
};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::timeout::TimeoutLayer;

use crate::modules::{
    enrollments, graduations, parents, participant_numbers, promotions, student_parents, students,
};
use crate::state::StudentState;

const MAX_UPLOAD_BODY_BYTES: usize = 6 * 1024 * 1024;

pub fn build_router(state: StudentState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let standard_timeout = Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS);
    let bulk_timeout = state.bulk_request_timeout;
    let health = health_router(state.pool.clone()).layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        standard_timeout,
    ));

    let standard_routes = Router::new()
        .merge(students::router())
        .merge(enrollments::router())
        .merge(parents::router())
        .merge(student_parents::router())
        .merge(participant_numbers::router())
        .merge(graduations::router())
        .merge(promotions::router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            standard_timeout,
        ));

    let upload_routes = with_upload_limits(students::upload_router(), MAX_UPLOAD_BODY_BYTES).layer(
        TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, standard_timeout),
    );

    let bulk_routes = students::bulk_router()
        .merge(enrollments::bulk_router())
        .merge(graduations::bulk_router())
        .merge(promotions::bulk_router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            bulk_timeout,
        ));

    let router = standard_routes
        .merge(upload_routes)
        .merge(bulk_routes)
        .with_state(state)
        .merge(health);

    apply_shared_layers(with_change_log(router, audit_log))
}

fn apply_shared_layers(router: Router) -> Router {
    with_request_log(router).layer(CatchPanicLayer::new())
}
