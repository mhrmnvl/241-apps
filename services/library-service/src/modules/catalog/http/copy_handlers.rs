use axum::extract::{Path, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::catalog::domain::BookCopy;
use crate::modules::catalog::use_cases::manage_copies::{
    CreateCopyInput, UpdateCopyInput, create_copy, delete_copy, find_copy_by_code,
    list_copies_by_title, update_copy,
};
use crate::state::LibraryState;

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route(
            "/library/titles/{title_id}/copies",
            get(handle_list_copies).post(handle_create_copy),
        )
        .route(
            "/library/copies/by-code/{copy_code}",
            get(handle_find_copy_by_code),
        )
        .route(
            "/library/copies/{id}",
            patch(handle_update_copy).delete(handle_delete_copy),
        )
}

#[utoipa::path(
    get,
    path = "/library/titles/{titleId}/copies",
    tag = "Library Catalog",
    params(("titleId" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<Vec<BookCopy>>))
)]
pub(crate) async fn handle_list_copies(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(title_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<BookCopy>>, AppError> {
    assert_permissions(&user, &["library-catalog.read"])?;
    Ok(ApiResponse::ok(
        list_copies_by_title(&state.pool, title_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/library/titles/{titleId}/copies",
    tag = "Library Catalog",
    params(("titleId" = Uuid, Path)),
    request_body = CreateCopyInput,
    responses((status = 201, body = ApiResponse<BookCopy>))
)]
pub(crate) async fn handle_create_copy(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(title_id): Path<Uuid>,
    Json(input): Json<CreateCopyInput>,
) -> Result<ApiResponse<BookCopy>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    Ok(ApiResponse::created(
        create_copy(&state.pool, title_id, input).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/library/copies/by-code/{copyCode}",
    tag = "Library Catalog",
    params(("copyCode" = String, Path)),
    responses((status = 200, body = ApiResponse<BookCopy>))
)]
pub(crate) async fn handle_find_copy_by_code(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(copy_code): Path<String>,
) -> Result<ApiResponse<BookCopy>, AppError> {
    assert_permissions(&user, &["library-catalog.read"])?;
    Ok(ApiResponse::ok(
        find_copy_by_code(&state.pool, &copy_code).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/library/copies/{id}",
    tag = "Library Catalog",
    params(("id" = Uuid, Path)),
    request_body = UpdateCopyInput,
    responses((status = 200, body = ApiResponse<BookCopy>))
)]
pub(crate) async fn handle_update_copy(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCopyInput>,
) -> Result<ApiResponse<BookCopy>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    Ok(ApiResponse::ok(update_copy(&state.pool, id, input).await?))
}

#[utoipa::path(
    delete,
    path = "/library/copies/{id}",
    tag = "Library Catalog",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<bool>))
)]
pub(crate) async fn handle_delete_copy(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    delete_copy(&state.pool, id).await?;
    Ok(ApiResponse::ok(true))
}
