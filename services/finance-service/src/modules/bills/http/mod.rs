pub(crate) mod crud;
pub(crate) mod workflow;

use axum::Router;
use axum::routing::{get, post};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-bills",
            get(crud::handle_list_bills).post(crud::handle_issue_bill),
        )
        .route("/finance-bills/{id}", get(crud::handle_get_bill))
        .route(
            "/finance-bills/{id}/adjust",
            post(workflow::handle_adjust_bill),
        )
        .route("/finance-bills/{id}/void", post(workflow::handle_void_bill))
}

pub(super) fn bulk_router() -> Router<FinanceState> {
    Router::new().route("/finance-bills/bulk-spp", post(crud::handle_bulk_spp))
}
