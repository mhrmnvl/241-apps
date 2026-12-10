pub(crate) mod cash;
pub(crate) mod fund;

use axum::Router;
use axum::routing::{get, post};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-cash-transfers",
            get(cash::handle_list_cash_transfers).post(cash::handle_create_cash_transfer),
        )
        .route(
            "/finance-cash-transfers/{id}/void",
            post(cash::handle_void_cash_transfer),
        )
        .route(
            "/finance-fund-transfers",
            get(fund::handle_list_fund_transfers).post(fund::handle_create_fund_transfer),
        )
        .route(
            "/finance-fund-transfers/{id}/void",
            post(fund::handle_void_fund_transfer),
        )
}
