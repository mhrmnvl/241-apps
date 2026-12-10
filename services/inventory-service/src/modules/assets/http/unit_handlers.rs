use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::write_asset_audit;
use crate::modules::assets::domain::{AssetUnitListQuery, InventoryAssetUnitDto};
use crate::modules::assets::use_cases::{
    AddUnitsInput, UpdateUnitInput, add_units, delete_unit, list_units, update_unit,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route("/inventory/assets/{id}/units", post(handle_add_units))
        .route("/inventory/asset-units", get(handle_list_units))
        .route(
            "/inventory/asset-units/{id}",
            patch(handle_update_unit).delete(handle_delete_unit),
        )
}

#[utoipa::path(
    post,
    path = "/inventory/assets/{id}/units",
    tag = "Inventory Assets",
    params(("id" = Uuid, Path)),
    request_body = AddUnitsInput,
    responses(
        (status = 201, body = ApiResponse<Vec<InventoryAssetUnitDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_add_units(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AddUnitsInput>,
) -> Result<ApiResponse<Vec<InventoryAssetUnitDto>>, AppError> {
    assert_permissions(&user, &["inventory-assets.create"])?;
    let units = add_units::execute(&state.pool, id, input).await?;
    write_asset_audit(
        &state,
        user.user_id,
        "inventory_asset_unit.create",
        "inventory_asset_unit",
        id,
    )
    .await;
    Ok(ApiResponse::created(units))
}

#[utoipa::path(
    get,
    path = "/inventory/asset-units",
    tag = "Inventory Assets",
    params(AssetUnitListQuery),
    responses(
        (status = 200, body = PaginatedResponse<InventoryAssetUnitDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_units(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<AssetUnitListQuery>,
) -> Result<PaginatedResponse<InventoryAssetUnitDto>, AppError> {
    assert_permissions(&user, &["inventory-assets.read"])?;
    let (items, total, page, limit) = list_units::execute(&state.pool, query).await?;
    Ok(PaginatedResponse::new(items, total, page, limit))
}

#[utoipa::path(
    patch,
    path = "/inventory/asset-units/{id}",
    tag = "Inventory Assets",
    params(("id" = Uuid, Path)),
    request_body = UpdateUnitInput,
    responses(
        (status = 200, body = ApiResponse<InventoryAssetUnitDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_unit(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateUnitInput>,
) -> Result<ApiResponse<InventoryAssetUnitDto>, AppError> {
    assert_permissions(&user, &["inventory-assets.update"])?;
    let updated = update_unit::execute(&state.pool, id, input).await?;
    write_asset_audit(
        &state,
        user.user_id,
        "inventory_asset_unit.update",
        "inventory_asset_unit",
        updated.id,
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/inventory/asset-units/{id}",
    tag = "Inventory Assets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Unit aset berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_unit(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["inventory-assets.delete"])?;
    delete_unit::execute(&state.pool, id).await?;
    write_asset_audit(
        &state,
        user.user_id,
        "inventory_asset_unit.delete",
        "inventory_asset_unit",
        id,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
