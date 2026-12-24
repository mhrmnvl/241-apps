pub(crate) mod dto;
pub(crate) mod handlers;
pub(crate) mod internal;
pub(crate) mod lifecycle;

use axum::Router;
use axum::routing::{get, post};

use crate::state::HrState;

pub(super) fn router() -> Router<HrState> {
    Router::new()
        .route(
            "/payroll/runs",
            get(handlers::handle_list_runs).post(handlers::handle_create_run),
        )
        .route("/payroll/runs/{id}", get(handlers::handle_get_run))
        .route(
            "/payroll/runs/{id}/recalculate",
            post(lifecycle::handle_recalculate_run),
        )
        .route(
            "/payroll/runs/{id}/submit",
            post(lifecycle::handle_submit_run),
        )
        .route(
            "/payroll/runs/{id}/approve",
            post(lifecycle::handle_approve_run),
        )
        .route(
            "/payroll/internal/runs",
            get(internal::handle_internal_list_runs),
        )
}
