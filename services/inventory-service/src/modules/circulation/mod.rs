pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub use domain::{
    CirculationUnitAssetDto, CirculationUnitDto, HistoryListQuery, InventoryHistoryDto,
    InventoryLoanDto, InventoryLoanItemDto, InventoryTransactionTypeDto, LoanListQuery,
    ReturnLoanItemInput,
};
pub use use_cases::{CreateLoanInput, ReturnLoanInput};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
