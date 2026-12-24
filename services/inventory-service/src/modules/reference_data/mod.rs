pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub(crate) use domain::{
    InventoryCategoryDto, InventoryConditionDto, InventoryFundingSourceDto, InventoryLocationDto,
    InventoryMetadataDto, InventoryStatusDto, InventoryStatusKey,
};
pub(crate) use use_cases::{
    CreateCategoryInput, CreateConditionInput, CreateFundingSourceInput, CreateLocationInput,
    CreateStatusInput, UpdateCategoryInput, UpdateConditionInput, UpdateFundingSourceInput,
    UpdateLocationInput, UpdateStatusInput,
};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
