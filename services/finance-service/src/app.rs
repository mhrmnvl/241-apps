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

use crate::state::FinanceState;

pub const MAX_UPLOAD_BODY_BYTES: usize = 6 * 1024 * 1024;

pub fn build_router(state: FinanceState) -> Router {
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

fn standard_router(state: FinanceState) -> Router {
    let health = health_router(state.pool.clone());
    Router::new()
        .merge(crate::modules::accounts::router())
        .merge(crate::modules::cash_accounts::router())
        .merge(crate::modules::funds::router())
        .merge(crate::modules::fiscal_periods::router())
        .merge(crate::modules::journals::router())
        .merge(crate::modules::cash_transactions::router())
        .merge(crate::modules::transfers::router())
        .merge(crate::modules::budgets::router())
        .merge(crate::modules::fee_configs::router())
        .merge(crate::modules::bills::router())
        .merge(crate::modules::payments::router())
        .merge(crate::modules::transfer_confirmations::router())
        .merge(crate::modules::cashier_deposits::router())
        .merge(crate::modules::savings::router())
        .merge(crate::modules::me_finance::router())
        .merge(crate::modules::integrations::router())
        .merge(crate::modules::dashboard::router())
        .merge(crate::modules::reports::router())
        .merge(crate::modules::references::router())
        .with_state(state)
        .merge(health)
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS),
        ))
}

fn upload_router(state: FinanceState) -> Router {
    let routes = Router::new()
        .merge(crate::modules::cash_transactions::upload_router())
        .merge(crate::modules::payments::upload_router())
        .merge(crate::modules::transfer_confirmations::upload_router())
        .with_state(state);
    with_upload_limits(routes, MAX_UPLOAD_BODY_BYTES).layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS),
    ))
}

fn bulk_router(state: FinanceState) -> Router {
    let bulk_timeout = state.bulk_request_timeout;
    Router::new()
        .merge(crate::modules::budgets::bulk_router())
        .merge(crate::modules::bills::bulk_router())
        .merge(crate::modules::integrations::bulk_router())
        .merge(crate::modules::reports::bulk_router())
        .with_state(state)
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            bulk_timeout,
        ))
}
