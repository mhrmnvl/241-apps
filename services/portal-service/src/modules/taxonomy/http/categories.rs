use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{
    CreateCategoryInput, PostCategoryDto, PublicPostCategoryDto, UpdateCategoryInput,
};
use super::super::use_cases::categories as use_cases;
use crate::shared::error::{CategoryInUseConflictEnvelope, PortalHttpError};
use crate::state::PortalState;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/categories",
            get(handle_list_categories).post(handle_create_category),
        )
        .route(
            "/portal/categories/{id}",
            patch(handle_update_category).delete(handle_delete_category),
        )
        .route(
            "/portal/public/categories",
            get(handle_list_public_categories),
        )
}

#[utoipa::path(
    get,
    path = "/portal/categories",
    tag = "Portal Categories",
    responses(
        (status = 200, body = ApiResponse<Vec<PostCategoryDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_categories(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<PostCategoryDto>>, AppError> {
    assert_permissions(&user, &["portal-categories.read"])?;
    Ok(ApiResponse::ok(use_cases::list_categories(&state).await?))
}

#[utoipa::path(
    post,
    path = "/portal/categories",
    tag = "Portal Categories",
    request_body = CreateCategoryInput,
    responses(
        (status = 201, body = ApiResponse<PostCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_category(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateCategoryInput>,
) -> Result<ApiResponse<PostCategoryDto>, AppError> {
    assert_permissions(&user, &["portal-categories.create"])?;
    Ok(ApiResponse::created(
        use_cases::create_category(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/categories/{id}",
    tag = "Portal Categories",
    params(("id" = Uuid, Path)),
    request_body = UpdateCategoryInput,
    responses(
        (status = 200, body = ApiResponse<PostCategoryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_category(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCategoryInput>,
) -> Result<ApiResponse<PostCategoryDto>, AppError> {
    assert_permissions(&user, &["portal-categories.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_category(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/categories/{id}",
    tag = "Portal Categories",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Kategori berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = CategoryInUseConflictEnvelope)
    )
)]
pub(crate) async fn handle_delete_category(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, PortalHttpError> {
    assert_permissions(&user, &["portal-categories.delete"])?;
    use_cases::delete_category(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/portal/public/categories",
    tag = "Portal Public Categories",
    responses(
        (status = 200, body = ApiResponse<Vec<PublicPostCategoryDto>>)
    )
)]
pub(crate) async fn handle_list_public_categories(
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<PublicPostCategoryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::list_public_categories(&state).await?,
    ))
}
