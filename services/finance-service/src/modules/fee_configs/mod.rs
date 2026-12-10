pub mod domain;
pub mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::{ConcessionRow, FeePackageItemRow, FeePackageRow, FeeTypeRow};
pub use repo::{
    find_fee_type_by_id, find_fee_types_by_ids, find_package_by_id, list_active_concessions,
};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
