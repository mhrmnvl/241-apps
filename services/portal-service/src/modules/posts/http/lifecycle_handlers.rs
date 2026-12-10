use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{PinPostInput, PostAdminDetailDto, PublishPostInput, VersionInput};
use super::super::use_cases::{lifecycle, lifecycle_delete};
use crate::shared::error::{PortalHttpError, UnprocessableEnvelope};
use crate::state::PortalState;

#[utoipa::path(
    post,
    path = "/portal/posts/{id}/publish",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    request_body = PublishPostInput,
    responses(
        (status = 200, body = ApiResponse<PostAdminDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 422, body = UnprocessableEnvelope)
    )
)]
pub(crate) async fn handle_publish_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PublishPostInput>,
) -> Result<ApiResponse<PostAdminDetailDto>, PortalHttpError> {
    assert_permissions(&user, &["portal-posts.publish"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        lifecycle::publish_post(&state, actor_id, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/posts/{id}/unpublish",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    request_body = VersionInput,
    responses(
        (status = 200, body = ApiResponse<PostAdminDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_unpublish_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<VersionInput>,
) -> Result<ApiResponse<PostAdminDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.publish"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        lifecycle::unpublish_post(&state, actor_id, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/posts/{id}/archive",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    request_body = VersionInput,
    responses(
        (status = 200, body = ApiResponse<PostAdminDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_archive_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<VersionInput>,
) -> Result<ApiResponse<PostAdminDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.publish"])?;
    Ok(ApiResponse::ok(
        lifecycle::archive_post(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/posts/{id}/pin",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    request_body = PinPostInput,
    responses(
        (status = 200, body = ApiResponse<PostAdminDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_pin_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PinPostInput>,
) -> Result<ApiResponse<PostAdminDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.publish"])?;
    Ok(ApiResponse::ok(
        lifecycle::pin_post(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/posts/{id}",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Konten berhasil dihapus"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-posts.delete"])?;
    let actor_id = user.user_uuid()?;
    lifecycle_delete::delete_post(&state, actor_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/portal/posts/{id}/restore",
    tag = "Portal Posts",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<PostAdminDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_restore_post(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<PostAdminDetailDto>, AppError> {
    assert_permissions(&user, &["portal-posts.delete"])?;
    Ok(ApiResponse::ok(
        lifecycle_delete::restore_post(&state, id).await?,
    ))
}
