use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderName, StatusCode};
use platform_core::change_log::with_change_log;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer, envelope_rejection,
    with_upload_limits,
};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::modules;
use crate::state::AssessmentState;

const MAX_UPLOAD_BODY_BYTES: usize = 3 * 1024 * 1024;
const MAX_PACKAGE_BODY_BYTES: usize = 6 * 1024 * 1024;

pub fn build_router(state: AssessmentState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let standard_timeout = Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS);
    let bulk_timeout = state.bulk_request_timeout;
    let health = health_router(state.pool.clone()).layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        standard_timeout,
    ));

    let standard_routes = modules::standard_router()
        .layer(DefaultBodyLimit::max(DEFAULT_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            standard_timeout,
        ));

    let with_bulk_timeout = |routes: Router<AssessmentState>| {
        routes.layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            bulk_timeout,
        ))
    };

    let router = standard_routes
        .merge(with_bulk_timeout(
            modules::bulk_router()
                .layer(DefaultBodyLimit::max(DEFAULT_BODY_LIMIT_BYTES))
                .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES)),
        ))
        .merge(with_bulk_timeout(with_upload_limits(
            modules::upload_router(),
            MAX_UPLOAD_BODY_BYTES,
        )))
        .merge(with_bulk_timeout(with_upload_limits(
            modules::package_router(),
            MAX_PACKAGE_BODY_BYTES,
        )))
        .with_state(state)
        .merge(health);

    apply_shared_layers(with_change_log(router, audit_log))
}

fn apply_shared_layers(router: Router) -> Router {
    let x_request_id = HeaderName::from_static("x-request-id");
    router
        .layer(axum::middleware::map_response(envelope_rejection))
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(x_request_id, MakeRequestUuid))
        .layer(CatchPanicLayer::new())
}
