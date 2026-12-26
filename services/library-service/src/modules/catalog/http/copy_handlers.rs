use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use crate::modules::catalog::domain::BookCopy;
use crate::modules::catalog::dto::{CreateCopyInput, UpdateCopyInput};
use crate::modules::catalog::use_cases::manage_copies::{
    create_copy, delete_copy, find_copy_by_code, list_copies_by_title, update_copy,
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
    responses((status = 204))
)]
pub(crate) async fn handle_delete_copy(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["library-catalog.manage"])?;
    delete_copy(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
