pub(crate) mod read;
pub(crate) mod write;

use axum::Router;
use axum::routing::{get, post};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-payments/deposits/unremitted",
            get(read::handle_list_unremitted_cash_receipts),
        )
        .route(
            "/finance-payments/deposits",
            get(read::handle_list_cashier_deposits).post(write::handle_create_cashier_deposit),
        )
        .route(
            "/finance-payments/deposits/{id}",
            get(read::handle_get_cashier_deposit).patch(write::handle_update_cashier_deposit),
        )
        .route(
            "/finance-payments/deposits/{id}/submit",
            post(write::handle_submit_cashier_deposit),
        )
        .route(
            "/finance-payments/deposits/{id}/receive",
            post(write::handle_receive_cashier_deposit),
        )
        .route(
            "/finance-payments/deposits/{id}/reject",
            post(write::handle_reject_cashier_deposit),
        )
}
