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
use crate::modules::reference_data::domain::{InventoryStatusDto, SearchQuery};
use crate::modules::reference_data::use_cases::statuses::{
    CreateStatusInput, UpdateStatusInput, create, delete, list, update,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/statuses",
            get(handle_list_statuses).post(handle_create_status),
        )
        .route(
            "/inventory/statuses/{id}",
            patch(handle_update_status).delete(handle_delete_status),
        )
}

#[utoipa::path(
    get,
    path = "/inventory/statuses",
    tag = "Inventory Reference Data",
    params(SearchQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<InventoryStatusDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_statuses(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<SearchQuery>,
) -> Result<ApiResponse<Vec<InventoryStatusDto>>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.read"])?;
    Ok(ApiResponse::ok(
        list(&state.pool, query.search.as_deref()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/inventory/statuses",
    tag = "Inventory Reference Data",
    request_body = CreateStatusInput,
    responses(
        (status = 201, body = ApiResponse<InventoryStatusDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_status(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateStatusInput>,
) -> Result<ApiResponse<InventoryStatusDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.create"])?;
    let created = create(&state.pool, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_status.create",
        "inventory_status",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/inventory/statuses/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    request_body = UpdateStatusInput,
    responses(
        (status = 200, body = ApiResponse<InventoryStatusDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_status(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateStatusInput>,
) -> Result<ApiResponse<InventoryStatusDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.update"])?;
    let updated = update(&state.pool, id, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_status.update",
        "inventory_status",
        updated.id,
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/inventory/statuses/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Status inventaris berhasil dihapus"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_status(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["inventory-reference-data.delete"])?;
    delete(&state.pool, id).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_status.delete",
        "inventory_status",
        id,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
