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
use crate::modules::reference_data::domain::{InventoryLocationDto, SearchQuery};
use crate::modules::reference_data::use_cases::locations::{
    CreateLocationInput, UpdateLocationInput, create, delete, list, update,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/locations",
            get(handle_list_locations).post(handle_create_location),
        )
        .route(
            "/inventory/locations/{id}",
            patch(handle_update_location).delete(handle_delete_location),
        )
}

#[utoipa::path(
    get,
    path = "/inventory/locations",
    tag = "Inventory Reference Data",
    params(SearchQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<InventoryLocationDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_locations(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<SearchQuery>,
) -> Result<ApiResponse<Vec<InventoryLocationDto>>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.read"])?;
    Ok(ApiResponse::ok(
        list(&state.pool, query.search.as_deref()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/inventory/locations",
    tag = "Inventory Reference Data",
    request_body = CreateLocationInput,
    responses(
        (status = 201, body = ApiResponse<InventoryLocationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_location(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateLocationInput>,
) -> Result<ApiResponse<InventoryLocationDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.create"])?;
    let created = create(&state.pool, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_location.create",
        "inventory_location",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/inventory/locations/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    request_body = UpdateLocationInput,
    responses(
        (status = 200, body = ApiResponse<InventoryLocationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_location(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateLocationInput>,
) -> Result<ApiResponse<InventoryLocationDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.update"])?;
    let updated = update(&state.pool, id, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_location.update",
        "inventory_location",
        updated.id,
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/inventory/locations/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Lokasi inventaris berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_location(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["inventory-reference-data.delete"])?;
    delete(&state.pool, id).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_location.delete",
        "inventory_location",
        id,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
