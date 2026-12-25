pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub(crate) use domain::{
    AssetUnitAssetRefDto, InventoryAssetCountDto, InventoryAssetDto, InventoryAssetUnitDto,
    InventoryRefSummaryDto,
};
pub(crate) use use_cases::{AddUnitsInput, CreateAssetInput, UpdateAssetInput, UpdateUnitInput};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
