pub(crate) mod crud;
pub(crate) mod proof;
pub(crate) mod workflow;

use axum::Router;
use axum::routing::{get, post, put};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-payments",
            get(crud::handle_list_payments).post(crud::handle_create_payment),
        )
        .route("/finance-payments/{id}", get(crud::handle_get_payment))
        .route(
            "/finance-payments/{id}/receipt",
            get(crud::handle_get_payment_receipt),
        )
        .route(
            "/finance-payments/{id}/void",
            post(workflow::handle_void_payment),
        )
        .route(
            "/finance-payments/{id}/proof",
            get(proof::handle_download_payment_proof),
        )
}

pub(super) fn upload_router() -> Router<FinanceState> {
    Router::new().route(
        "/finance-payments/{id}/proof",
        put(proof::handle_upload_payment_proof),
    )
}
