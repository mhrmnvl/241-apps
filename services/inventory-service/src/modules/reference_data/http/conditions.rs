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
use crate::modules::reference_data::domain::{InventoryConditionDto, SearchQuery};
use crate::modules::reference_data::use_cases::conditions::{
    CreateConditionInput, UpdateConditionInput, create, delete, list, update,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/conditions",
            get(handle_list_conditions).post(handle_create_condition),
        )
        .route(
            "/inventory/conditions/{id}",
            patch(handle_update_condition).delete(handle_delete_condition),
        )
}

#[utoipa::path(
    get,
    path = "/inventory/conditions",
    tag = "Inventory Reference Data",
    params(SearchQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<InventoryConditionDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_conditions(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<SearchQuery>,
) -> Result<ApiResponse<Vec<InventoryConditionDto>>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.read"])?;
    Ok(ApiResponse::ok(
        list(&state.pool, query.search.as_deref()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/inventory/conditions",
    tag = "Inventory Reference Data",
    request_body = CreateConditionInput,
    responses(
        (status = 201, body = ApiResponse<InventoryConditionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_condition(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateConditionInput>,
) -> Result<ApiResponse<InventoryConditionDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.create"])?;
    let created = create(&state.pool, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_condition.create",
        "inventory_condition",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/inventory/conditions/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    request_body = UpdateConditionInput,
    responses(
        (status = 200, body = ApiResponse<InventoryConditionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_condition(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateConditionInput>,
) -> Result<ApiResponse<InventoryConditionDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.update"])?;
    let updated = update(&state.pool, id, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_condition.update",
        "inventory_condition",
        updated.id,
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/inventory/conditions/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Kondisi inventaris berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_condition(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["inventory-reference-data.delete"])?;
    delete(&state.pool, id).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_condition.delete",
        "inventory_condition",
        id,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
