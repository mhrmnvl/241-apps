use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderName, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use platform_core::change_log::with_change_log;
use platform_core::error::AppError;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer, envelope_rejection,
    parallel_uploads_layer,
};
use platform_core::storage::upload_guard::file_too_large;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::cors::{CorsOrigins, cors_mw};
use crate::modules;
use crate::state::ExamState;

pub const PUBLIC_BODY_LIMIT_BYTES: usize = 64 * 1024;
pub const SYNC_BULK_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const UPLOAD_1MB_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const UPLOAD_2MB_BODY_LIMIT_BYTES: usize = 3 * 1024 * 1024;
pub const UPLOAD_10MB_BODY_LIMIT_BYTES: usize = 11 * 1024 * 1024;

const MB: usize = 1024 * 1024;

async fn map_payload_too_large_mw(
    State(max_file_bytes): State<Option<usize>>,
    req: Request,
    next: Next,
) -> Response {
    let resp = next.run(req).await;
    if resp.status() != StatusCode::PAYLOAD_TOO_LARGE {
        return resp;
    }
    let is_json = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    if is_json {
        return resp;
    }
    max_file_bytes
        .map_or_else(
            || AppError::payload_too_large("PAYLOAD_TOO_LARGE"),
            file_too_large,
        )
        .into_response()
}

fn with_limits<S>(
    router: Router<S>,
    body_limit: usize,
    timeout: Duration,
    max_file_bytes: Option<usize>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router
        .layer(DefaultBodyLimit::max(body_limit))
        .layer(body_limit_layer(body_limit))
        .layer(middleware::from_fn_with_state(
            max_file_bytes,
            map_payload_too_large_mw,
        ))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            timeout,
        ))
}

fn build_api_routes(standard_timeout: Duration, bulk_timeout: Duration) -> Router<ExamState> {
    let uploads = parallel_uploads_layer();
    let tiers = [
        (
            modules::public_router(),
            PUBLIC_BODY_LIMIT_BYTES,
            standard_timeout,
            None,
        ),
        (
            modules::standard_router(),
            DEFAULT_BODY_LIMIT_BYTES,
            standard_timeout,
            None,
        ),
        (
            modules::sync_bulk_router(),
            SYNC_BULK_BODY_LIMIT_BYTES,
            bulk_timeout,
            None,
        ),
        (
            modules::upload_1mb_router().layer(uploads.clone()),
            UPLOAD_1MB_BODY_LIMIT_BYTES,
            bulk_timeout,
            Some(MB),
        ),
        (
            modules::upload_2mb_router().layer(uploads.clone()),
            UPLOAD_2MB_BODY_LIMIT_BYTES,
            bulk_timeout,
            Some(2 * MB),
        ),
        (
            modules::upload_10mb_router().layer(uploads.clone()),
            UPLOAD_10MB_BODY_LIMIT_BYTES,
            bulk_timeout,
            Some(10 * MB),
        ),
    ];
    tiers
        .into_iter()
        .fold(Router::new(), |acc, (sub, limit, timeout, max_file)| {
            acc.merge(with_limits(sub, limit, timeout, max_file))
        })
}

pub fn build_router(state: ExamState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let standard_timeout = Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS);
    let bulk_timeout = state.bulk_request_timeout;
    let cors = CorsOrigins::from_origins(&state.allowed_origins);
    let health = with_limits(
        health_router(state.pool.clone()),
        PUBLIC_BODY_LIMIT_BYTES,
        standard_timeout,
        None,
    );
    let router = build_api_routes(standard_timeout, bulk_timeout)
        .with_state(state)
        .merge(health)
        .layer(middleware::from_fn_with_state(cors, cors_mw));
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
