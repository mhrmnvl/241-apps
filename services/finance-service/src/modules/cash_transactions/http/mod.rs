pub(crate) mod crud;
pub(crate) mod proof;
pub(crate) mod workflow;

use axum::Router;
use axum::routing::{get, post, put};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-transactions",
            get(crud::handle_list_cash_transactions).post(crud::handle_create_cash_transaction),
        )
        .route(
            "/finance-transactions/{id}",
            get(crud::handle_get_cash_transaction).patch(crud::handle_update_cash_transaction),
        )
        .route(
            "/finance-transactions/{id}/submit",
            post(workflow::handle_submit_cash_transaction),
        )
        .route(
            "/finance-transactions/{id}/approve",
            post(workflow::handle_approve_cash_transaction),
        )
        .route(
            "/finance-transactions/{id}/reject",
            post(workflow::handle_reject_cash_transaction),
        )
        .route(
            "/finance-transactions/{id}/void",
            post(workflow::handle_void_cash_transaction),
        )
        .route(
            "/finance-transactions/{id}/proof",
            get(proof::handle_download_cash_transaction_proof),
        )
}

pub(super) fn upload_router() -> Router<FinanceState> {
    Router::new().route(
        "/finance-transactions/{id}/proof",
        put(proof::handle_upload_cash_transaction_proof),
    )
}
