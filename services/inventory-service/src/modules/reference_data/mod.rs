pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub use domain::{
    InventoryCategoryDto, InventoryConditionDto, InventoryFundingSourceDto, InventoryLocationDto,
    InventoryMetadataDto, InventoryStatusDto, InventoryStatusKey, SearchQuery, bps_to_percent,
    percent_to_bps, require_trimmed_len,
};
pub use use_cases::{
    CreateCategoryInput, CreateConditionInput, CreateFundingSourceInput, CreateLocationInput,
    CreateStatusInput, UpdateCategoryInput, UpdateConditionInput, UpdateFundingSourceInput,
    UpdateLocationInput, UpdateStatusInput,
};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
