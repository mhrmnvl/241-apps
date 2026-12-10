pub mod domain;
pub mod dto;
mod excel;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::{ActiveBudgetSummary, BudgetCheckResult};
pub use use_cases::check_outflow::{check_outflow_tx, get_active_budget_summary};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<FinanceState> {
    http::bulk_router()
}
