use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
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

use crate::modules::{
    announcements, applicant, applications, bank_accounts, decisions, document_reviews,
    document_types, downloads, enrollments, files, internal, landing, late_documents,
    notifications, payments, waves,
};
use crate::state::AdmissionState;

pub const MAX_UPLOAD_BODY_BYTES: usize = 11 * 1024 * 1024;
pub const UPLOAD_REQUEST_TIMEOUT_SECS: u64 = 30;

pub fn build_router(state: AdmissionState) -> Router {
    let audit_log = Arc::clone(&state.audit_log);
    let x_request_id = http::HeaderName::from_static("x-request-id");
    let routes = standard_router(state.clone())
        .merge(upload_router(state.clone()))
        .merge(bulk_router(state));
    with_change_log(routes, audit_log)
        .layer(axum::middleware::map_response(envelope_rejection))
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(x_request_id, MakeRequestUuid))
        .layer(CatchPanicLayer::new())
}

fn standard_router(state: AdmissionState) -> Router {
    let health = health_router(state.pool.clone());
    Router::new()
        .merge(applicant::router())
        .merge(applications::router())
        .merge(document_reviews::router())
        .merge(payments::router())
        .merge(decisions::router())
        .merge(enrollments::router())
        .merge(late_documents::router())
        .merge(files::router())
        .merge(notifications::router())
        .merge(waves::router())
        .merge(bank_accounts::router())
        .merge(document_types::router())
        .merge(announcements::router())
        .merge(downloads::router())
        .merge(landing::router())
        .merge(internal::router())
        .with_state(state)
        .merge(health)
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS),
        ))
}

fn upload_router(state: AdmissionState) -> Router {
    let routes = Router::new()
        .merge(applicant::upload_router())
        .merge(applications::upload_router())
        .merge(payments::upload_router())
        .merge(late_documents::upload_router())
        .merge(downloads::upload_router())
        .merge(landing::upload_router())
        .with_state(state);
    with_upload_limits(routes, MAX_UPLOAD_BODY_BYTES).layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        Duration::from_secs(UPLOAD_REQUEST_TIMEOUT_SECS),
    ))
}

fn bulk_router(state: AdmissionState) -> Router {
    let bulk_timeout = state.bulk_request_timeout;
    Router::new()
        .merge(decisions::bulk_router())
        .merge(enrollments::bulk_router())
        .merge(document_types::bulk_router())
        .merge(announcements::bulk_router())
        .with_state(state)
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            bulk_timeout,
        ))
}
