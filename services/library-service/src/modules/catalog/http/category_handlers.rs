use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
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
    responses((status = 204))
)]
pub(crate) async fn handle_delete_category(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    delete_category(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
