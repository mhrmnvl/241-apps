pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub use domain::{
    AssetListQuery, AssetUnitAssetRefDto, AssetUnitListQuery, InventoryAssetCountDto,
    InventoryAssetDto, InventoryAssetUnitDto, InventoryRefSummaryDto,
};
pub use use_cases::{AddUnitsInput, CreateAssetInput, UpdateAssetInput, UpdateUnitInput};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
