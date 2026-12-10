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
use crate::modules::reference_data::domain::{InventoryCategoryDto, SearchQuery};
use crate::modules::reference_data::use_cases::categories::{
    CreateCategoryInput, UpdateCategoryInput, create, delete, list, update,
};
use crate::state::InventoryState;

pub(super) fn router() -> Router<InventoryState> {
    Router::new()
        .route(
            "/inventory/categories",
            get(handle_list_categories).post(handle_create_category),
        )
        .route(
            "/inventory/categories/{id}",
            patch(handle_update_category).delete(handle_delete_category),
        )
}

#[utoipa::path(
    get,
    path = "/inventory/categories",
    tag = "Inventory Reference Data",
    params(SearchQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<InventoryCategoryDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_categories(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Query(query): Query<SearchQuery>,
) -> Result<ApiResponse<Vec<InventoryCategoryDto>>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.read"])?;
    Ok(ApiResponse::ok(
        list(&state.pool, query.search.as_deref()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/inventory/categories",
    tag = "Inventory Reference Data",
    request_body = CreateCategoryInput,
    responses(
        (status = 201, body = ApiResponse<InventoryCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_category(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Json(input): Json<CreateCategoryInput>,
) -> Result<ApiResponse<InventoryCategoryDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.create"])?;
    let created = create(&state.pool, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_category.create",
        "inventory_category",
        created.id,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/inventory/categories/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    request_body = UpdateCategoryInput,
    responses(
        (status = 200, body = ApiResponse<InventoryCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_category(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCategoryInput>,
) -> Result<ApiResponse<InventoryCategoryDto>, AppError> {
    assert_permissions(&user, &["inventory-reference-data.update"])?;
    let updated = update(&state.pool, id, input).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_category.update",
        "inventory_category",
        updated.id,
    )
    .await;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/inventory/categories/{id}",
    tag = "Inventory Reference Data",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Kategori inventaris berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_category(
    user: AuthenticatedUser,
    State(state): State<InventoryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["inventory-reference-data.delete"])?;
    delete(&state.pool, id).await?;
    write_ref_audit(
        &state,
        user.user_id,
        "inventory_category.delete",
        "inventory_category",
        id,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
