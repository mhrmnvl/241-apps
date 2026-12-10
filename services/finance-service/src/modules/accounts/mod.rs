pub mod domain;
pub mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::AccountRow;
pub use repo::{allocate_cash_posting_coa_tx, find_account_by_code_tx, find_account_by_id_tx};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
