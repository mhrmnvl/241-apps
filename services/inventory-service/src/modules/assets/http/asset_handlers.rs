use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::write_asset_audit;
use crate::modules::assets::domain::{AssetListQuery, InventoryAssetDto};
use crate::modules::assets::use_cases::{
    CreateAssetInput, UpdateAssetInput, create_asset, delete_asset, get_asset, list_assets,
    update_asset,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/assets",
            get(handle_list_assets).post(handle_create_asset),
        )
        .route(
            "/inventory/assets/{id}",
            get(handle_get_asset)
                .patch(handle_update_asset)
                .delete(handle_delete_asset),
        )
}

#[utoipa::path(
    get,
    path = "/inventory/assets",
    tag = "Inventory Assets",
    params(AssetListQuery),
    responses(
        (status = 200, body = PaginatedResponse<InventoryAssetDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_assets(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<AssetListQuery>,
) -> Result<PaginatedResponse<InventoryAssetDto>, AppError> {
    assert_permissions(&user, &["inventory-assets.read"])?;
    let (items, total, page, limit) = list_assets::execute(&state.pool, query).await?;
    Ok(PaginatedResponse::new(items, total, page, limit))
}

#[utoipa::path(
    post,
    path = "/inventory/assets",
    tag = "Inventory Assets",
    request_body = CreateAssetInput,
    responses(
        (status = 201, body = ApiResponse<InventoryAssetDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_asset(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateAssetInput>,
) -> Result<ApiResponse<InventoryAssetDto>, AppError> {
    assert_permissions(&user, &["inventory-assets.create"])?;
    let created = create_asset::execute(&state.pool, input).await?;
    write_asset_audit(
        &state,
        user.user_id,
        "inventory_asset.create",
        "inventory_asset",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    get,
    path = "/inventory/assets/{id}",
    tag = "Inventory Assets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<InventoryAssetDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_asset(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<InventoryAssetDto>, AppError> {
    assert_permissions(&user, &["inventory-assets.read"])?;
    Ok(ApiResponse::ok(get_asset::execute(&state.pool, id).await?))
}

#[utoipa::path(
    patch,
    path = "/inventory/assets/{id}",
    tag = "Inventory Assets",
    params(("id" = Uuid, Path)),
    request_body = UpdateAssetInput,
    responses(
        (status = 200, body = ApiResponse<InventoryAssetDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_asset(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateAssetInput>,
) -> Result<ApiResponse<InventoryAssetDto>, AppError> {
    assert_permissions(&user, &["inventory-assets.update"])?;
    let updated = update_asset::execute(&state.pool, id, input).await?;
    write_asset_audit(
        &state,
        user.user_id,
        "inventory_asset.update",
        "inventory_asset",
        updated.id,
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/inventory/assets/{id}",
    tag = "Inventory Assets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Aset inventaris berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_asset(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["inventory-assets.delete"])?;
    delete_asset::execute(&state.pool, id).await?;
    write_asset_audit(
        &state,
        user.user_id,
        "inventory_asset.delete",
        "inventory_asset",
        id,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
