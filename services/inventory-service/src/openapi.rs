use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;

use crate::modules::assets::http::{asset_handlers, unit_handlers};
use crate::modules::assets::{
    AddUnitsInput, AssetUnitAssetRefDto, CreateAssetInput, InventoryAssetCountDto,
    InventoryAssetDto, InventoryAssetUnitDto, InventoryRefSummaryDto, UpdateAssetInput,
    UpdateUnitInput,
};
use crate::modules::circulation::http::{history_handlers, loan_handlers};
use crate::modules::circulation::{
    CirculationUnitAssetDto, CirculationUnitDto, CreateLoanInput, InventoryHistoryDto,
    InventoryLoanDto, InventoryLoanItemDto, InventoryTransactionTypeDto, ReturnLoanInput,
    ReturnLoanItemInput,
};
use crate::modules::reference_data::http::{
    categories as cat_http, conditions as cond_http, funding_sources as fs_http,
    locations as loc_http, metadata as meta_http, statuses as status_http,
};
use crate::modules::reference_data::{
    CreateCategoryInput, CreateConditionInput, CreateFundingSourceInput, CreateLocationInput,
    CreateStatusInput, InventoryCategoryDto, InventoryConditionDto, InventoryFundingSourceDto,
    InventoryLocationDto, InventoryMetadataDto, InventoryStatusDto, InventoryStatusKey,
    UpdateCategoryInput, UpdateConditionInput, UpdateFundingSourceInput, UpdateLocationInput,
    UpdateStatusInput,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Inventory Service API"),
    paths(
        meta_http::handle_get_metadata,
        cat_http::handle_list_categories,
        cat_http::handle_create_category,
        cat_http::handle_update_category,
        cat_http::handle_delete_category,
        loc_http::handle_list_locations,
        loc_http::handle_create_location,
        loc_http::handle_update_location,
        loc_http::handle_delete_location,
        cond_http::handle_list_conditions,
        cond_http::handle_create_condition,
        cond_http::handle_update_condition,
        cond_http::handle_delete_condition,
        status_http::handle_list_statuses,
        status_http::handle_create_status,
        status_http::handle_update_status,
        status_http::handle_delete_status,
        fs_http::handle_list_funding_sources,
        fs_http::handle_create_funding_source,
        fs_http::handle_update_funding_source,
        fs_http::handle_delete_funding_source,
        asset_handlers::handle_list_assets,
        asset_handlers::handle_create_asset,
        asset_handlers::handle_get_asset,
        asset_handlers::handle_update_asset,
        asset_handlers::handle_delete_asset,
        unit_handlers::handle_add_units,
        unit_handlers::handle_list_units,
        unit_handlers::handle_update_unit,
        unit_handlers::handle_delete_unit,
        loan_handlers::handle_list_loans,
        loan_handlers::handle_create_loan,
        loan_handlers::handle_get_loan,
        loan_handlers::handle_return_loan,
        history_handlers::handle_list_histories,
    ),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        InventoryStatusKey,
        InventoryCategoryDto,
        CreateCategoryInput,
        UpdateCategoryInput,
        InventoryLocationDto,
        CreateLocationInput,
        UpdateLocationInput,
        InventoryConditionDto,
        CreateConditionInput,
        UpdateConditionInput,
        InventoryStatusDto,
        CreateStatusInput,
        UpdateStatusInput,
        InventoryFundingSourceDto,
        CreateFundingSourceInput,
        UpdateFundingSourceInput,
        InventoryMetadataDto,
        InventoryRefSummaryDto,
        AssetUnitAssetRefDto,
        InventoryAssetCountDto,
        InventoryAssetUnitDto,
        InventoryAssetDto,
        CreateAssetInput,
        UpdateAssetInput,
        AddUnitsInput,
        UpdateUnitInput,
        CirculationUnitAssetDto,
        CirculationUnitDto,
        InventoryLoanItemDto,
        InventoryLoanDto,
        InventoryTransactionTypeDto,
        InventoryHistoryDto,
        CreateLoanInput,
        ReturnLoanItemInput,
        ReturnLoanInput,
    ))
)]
pub struct InventoryOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = InventoryOpenApi::openapi();
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
