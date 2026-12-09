use axum::extract::{Path, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::catalog::domain::BookCategory;
use crate::modules::catalog::use_cases::manage_categories::{
    CreateCategoryInput, UpdateCategoryInput, create_category, delete_category, list_categories,
    update_category,
};
use crate::state::LibraryState;

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route(
            "/library/categories",
            get(handle_list_categories).post(handle_create_category),
        )
        .route(
            "/library/categories/{id}",
            patch(handle_update_category).delete(handle_delete_category),
        )
}

#[utoipa::path(
    get,
    path = "/library/categories",
    tag = "Library Catalog",
    responses((status = 200, body = ApiResponse<Vec<BookCategory>>))
)]
pub(crate) async fn handle_list_categories(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
) -> Result<ApiResponse<Vec<BookCategory>>, AppError> {
    assert_permissions(&user, &["library-catalog.read"])?;
    Ok(ApiResponse::ok(list_categories(&state.pool).await?))
}

#[utoipa::path(
    post,
    path = "/library/categories",
    tag = "Library Catalog",
    request_body = CreateCategoryInput,
    responses((status = 201, body = ApiResponse<BookCategory>))
)]
pub(crate) async fn handle_create_category(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Json(input): Json<CreateCategoryInput>,
) -> Result<ApiResponse<BookCategory>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    Ok(ApiResponse::created(
        create_category(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/library/categories/{id}",
    tag = "Library Catalog",
    params(("id" = Uuid, Path)),
    request_body = UpdateCategoryInput,
    responses((status = 200, body = ApiResponse<BookCategory>))
)]
pub(crate) async fn handle_update_category(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCategoryInput>,
) -> Result<ApiResponse<BookCategory>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    Ok(ApiResponse::ok(
        update_category(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/library/categories/{id}",
    tag = "Library Catalog",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<bool>))
)]
pub(crate) async fn handle_delete_category(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    delete_category(&state.pool, id).await?;
    Ok(ApiResponse::ok(true))
}
