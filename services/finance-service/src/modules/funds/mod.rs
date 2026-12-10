pub mod domain;
pub mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::{CategoryRow, FundRow};
pub use repo::{
    find_category_by_id_tx, find_fund_by_code_tx, find_fund_by_id_tx, find_funds_by_ids_tx,
    list_active_categories_by_fund_ids_tx,
};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
