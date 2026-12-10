use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::write_ref_audit;
use crate::modules::reference_data::domain::{InventoryFundingSourceDto, SearchQuery};
use crate::modules::reference_data::use_cases::funding_sources::{
    CreateFundingSourceInput, UpdateFundingSourceInput, create, delete, list, update,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/funding-sources",
            get(handle_list_funding_sources).post(handle_create_funding_source),
        )
        .route(
            "/inventory/funding-sources/{id}",
            patch(handle_update_funding_source).delete(handle_delete_funding_source),
        )
}

#[utoipa::path(
    get,
    path = "/inventory/funding-sources",
    tag = "Inventory Reference Data",
    params(SearchQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<InventoryFundingSourceDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_funding_sources(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<SearchQuery>,
) -> Result<ApiResponse<Vec<InventoryFundingSourceDto>>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.read"])?;
    Ok(ApiResponse::ok(
        list(&state.pool, query.search.as_deref()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/inventory/funding-sources",
    tag = "Inventory Reference Data",
    request_body = CreateFundingSourceInput,
    responses(
        (status = 201, body = ApiResponse<InventoryFundingSourceDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_funding_source(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateFundingSourceInput>,
) -> Result<ApiResponse<InventoryFundingSourceDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.create"])?;
    let created = create(&state.pool, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_funding_source.create",
        "inventory_funding_source",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/inventory/funding-sources/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    request_body = UpdateFundingSourceInput,
    responses(
        (status = 200, body = ApiResponse<InventoryFundingSourceDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_funding_source(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateFundingSourceInput>,
) -> Result<ApiResponse<InventoryFundingSourceDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.update"])?;
    let updated = update(&state.pool, id, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_funding_source.update",
        "inventory_funding_source",
        updated.id,
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/inventory/funding-sources/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Sumber dana inventaris berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_funding_source(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["inventory-reference-data.delete"])?;
    delete(&state.pool, id).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_funding_source.delete",
        "inventory_funding_source",
        id,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
