pub mod domain;
pub mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::{SavingsAccountRow, SavingsTransactionRow};
pub use repo::{find_account_by_user_id, sum_total_liability};
pub use use_cases::list_transactions::{PayerSavingsPage, get_savings_for_payer};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
