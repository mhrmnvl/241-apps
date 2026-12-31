use axum::Json;
use axum::extract::{Path, Query, State};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{CreateStoryRequest, StoryAdminDto, StoryListQuery, UpdateStoryRequest};
use super::super::use_cases;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/stories",
    tag = "Portal Stories",
    params(StoryListQuery),
    responses(
        (status = 200, body = PaginatedResponse<StoryAdminDto>),
    )
)]
pub(crate) async fn handle_list_stories(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<StoryListQuery>,
) -> Result<PaginatedResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.read"])?;
    use_cases::list_stories(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/stories/{id}",
    tag = "Portal Stories",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StoryAdminDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.read"])?;
    Ok(ApiResponse::ok(use_cases::get_story(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/portal/stories",
    tag = "Portal Stories",
    request_body = CreateStoryRequest,
    responses(
        (status = 201, body = ApiResponse<StoryAdminDto>),
    )
)]
pub(crate) async fn handle_create_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateStoryRequest>,
) -> Result<ApiResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create_story(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/stories/{id}",
    tag = "Portal Stories",
    params(("id" = Uuid, Path)),
    request_body = UpdateStoryRequest,
    responses(
        (status = 200, body = ApiResponse<StoryAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_update_story(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateStoryRequest>,
) -> Result<ApiResponse<StoryAdminDto>, AppError> {
    assert_permissions(&user, &["portal-stories.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_story(&state, id, input).await?,
    ))
}
