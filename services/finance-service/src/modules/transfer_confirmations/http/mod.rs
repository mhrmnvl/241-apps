pub(crate) mod admin;
pub(crate) mod me;
mod me_multipart;

use axum::Router;
use axum::routing::{get, post};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/me/finance/bank-accounts",
            get(me::handle_list_bank_accounts),
        )
        .route(
            "/me/finance/transfer-confirmations",
            get(me::handle_list_me_transfer_confirmations),
        )
        .route(
            "/me/finance/transfer-confirmations/{id}/proof",
            get(me::handle_download_me_transfer_confirmation_proof),
        )
        .route(
            "/finance-payments/transfer-confirmations",
            get(admin::handle_list_transfer_confirmations),
        )
        .route(
            "/finance-payments/transfer-confirmations/{id}/proof",
            get(admin::handle_download_transfer_confirmation_proof),
        )
        .route(
            "/finance-payments/transfer-confirmations/{id}/approve",
            post(admin::handle_approve_transfer_confirmation),
        )
        .route(
            "/finance-payments/transfer-confirmations/{id}/reject",
            post(admin::handle_reject_transfer_confirmation),
        )
}

pub(super) fn upload_router() -> Router<FinanceState> {
    Router::new().route(
        "/me/finance/transfer-confirmations",
        post(me::handle_create_me_transfer_confirmation),
    )
}
