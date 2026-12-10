pub mod domain;
pub mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::CashAccountRow;
pub use repo::{find_cash_account_by_id_tx, list_active_bank_accounts};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
