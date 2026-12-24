pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub(crate) use domain::{
    CirculationUnitAssetDto, CirculationUnitDto, InventoryHistoryDto, InventoryLoanDto,
    InventoryLoanItemDto, InventoryTransactionTypeDto, ReturnLoanItemInput,
};
pub(crate) use use_cases::{CreateLoanInput, ReturnLoanInput};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
