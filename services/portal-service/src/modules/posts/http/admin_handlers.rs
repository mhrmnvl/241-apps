use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{
    AdminPostListQuery, CreatePostInput, PostAdminDetailDto, PostAdminSummaryDto, PostDetailDto,
    UpdatePostInput,
};
use super::super::use_cases::{create_post, reads, update_post};
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/posts",
    tag = "Portal Posts",
    params(AdminPostListQuery),
    responses(
        (status = 200, body = PaginatedResponse<PostAdminSummaryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_posts(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<AdminPostListQuery>,
) -> Result<PaginatedResponse<PostAdminSummaryDto>, AppError> {
    assert_permissions(&user, &["portal-posts.read"])?;
    reads::list_admin_posts(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/posts/{id}",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PostAdminDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PostAdminDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.read"])?;
    Ok(ApiResponse::ok(reads::get_admin_post(&state, id).await?))
}

#[utoipa::path(
    get,
    path = "/portal/posts/{id}/preview",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PostDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_preview_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PostDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.read"])?;
    Ok(ApiResponse::ok(
        reads::preview_admin_post(&state, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/posts",
    tag = "Portal Posts",
    request_body = CreatePostInput,
    responses(
        (status = 201, body = ApiResponse<PostAdminDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreatePostInput>,
) -> Result<ApiResponse<PostAdminDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        create_post::create_post(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/posts/{id}",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    request_body = UpdatePostInput,
    responses(
        (status = 200, body = ApiResponse<PostAdminDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdatePostInput>,
) -> Result<ApiResponse<PostAdminDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.update"])?;
    Ok(ApiResponse::ok(
        update_post::update_post(&state, id, input).await?,
    ))
}
