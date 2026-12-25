use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{CreateTagInput, PostTagDto, TagSearchQuery, UpdateTagInput};
use super::super::use_cases::tags as use_cases;
use crate::state::PortalState;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/tags",
            get(handle_list_tags).post(handle_create_tag),
        )
        .route(
            "/portal/tags/{id}",
            patch(handle_update_tag).delete(handle_delete_tag),
        )
        .route("/portal/public/tags", get(handle_list_public_tags))
}

#[utoipa::path(
    get,
    path = "/portal/tags",
    tag = "Portal Tags",
    params(TagSearchQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<PostTagDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_tags(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<TagSearchQuery>,
) -> Result<ApiResponse<Vec<PostTagDto>>, AppError> {
    assert_permissions(&user, &["portal-tags.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list_tags(&state, query.search.as_deref()).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/tags",
    tag = "Portal Tags",
    request_body = CreateTagInput,
    responses(
        (status = 201, body = ApiResponse<PostTagDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_tag(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateTagInput>,
) -> Result<ApiResponse<PostTagDto>, AppError> {
    assert_permissions(&user, &["portal-tags.create"])?;
    Ok(ApiResponse::created(
        use_cases::create_tag(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/tags/{id}",
    tag = "Portal Tags",
    params(("id" = Uuid, Path)),
    request_body = UpdateTagInput,
    responses(
        (status = 200, body = ApiResponse<PostTagDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_tag(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTagInput>,
) -> Result<ApiResponse<PostTagDto>, AppError> {
    assert_permissions(&user, &["portal-tags.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_tag(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/tags/{id}",
    tag = "Portal Tags",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Tag deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_tag(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-tags.delete"])?;
    use_cases::delete_tag(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/portal/public/tags",
    tag = "Portal Public Tags",
    security(()),
    responses(
        (status = 200, body = ApiResponse<Vec<PostTagDto>>)
    )
)]
pub(crate) async fn handle_list_public_tags(
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<PostTagDto>>, AppError> {
    Ok(ApiResponse::ok(use_cases::list_public_tags(&state).await?))
}
