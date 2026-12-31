use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::StoryAdminDto;
use super::super::use_cases;
use crate::shared::content::lifecycle::{
    ContentVersionRequest, LifecycleStep, PublishContentRequest,
};
use crate::state::PortalState;

#[utoipa::path(
    post,
    path = "/portal/stories/{id}/publish",
    tag = "Portal Stories",
    params(("id" = Uuid, Path)),
    request_body = PublishContentRequest,
    responses(
        (status = 200, body = ApiResponse<StoryAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_publish_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PublishContentRequest>,
) -> Result<ApiResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_story(&state, id, LifecycleStep::Publish(input)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/stories/{id}/unpublish",
    tag = "Portal Stories",
    params(("id" = Uuid, Path)),
    request_body = ContentVersionRequest,
    responses(
        (status = 200, body = ApiResponse<StoryAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_unpublish_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ContentVersionRequest>,
) -> Result<ApiResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_story(&state, id, LifecycleStep::Unpublish(input)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/stories/{id}/archive",
    tag = "Portal Stories",
    params(("id" = Uuid, Path)),
    request_body = ContentVersionRequest,
    responses(
        (status = 200, body = ApiResponse<StoryAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_archive_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ContentVersionRequest>,
) -> Result<ApiResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_story(&state, id, LifecycleStep::Archive(input)).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/stories/{id}",
    tag = "Portal Stories",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Story deleted"),
        (status = 404)
    )
)]
pub(crate) async fn handle_delete_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-stories.delete"])?;
    use_cases::change_story(&state, id, LifecycleStep::Delete).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/portal/stories/{id}/restore",
    tag = "Portal Stories",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StoryAdminDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_restore_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::change_story(&state, id, LifecycleStep::Restore).await?,
    ))
}
