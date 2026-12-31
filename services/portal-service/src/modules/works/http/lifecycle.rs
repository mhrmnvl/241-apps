use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::WorkAdminDto;
use super::super::use_cases;
use crate::shared::content::lifecycle::{
    ContentVersionRequest, LifecycleStep, PublishContentRequest,
};
use crate::state::PortalState;

#[utoipa::path(
    post,
    path = "/portal/works/{id}/publish",
    tag = "Portal Works",
    params(("id" = Uuid, Path)),
    request_body = PublishContentRequest,
    responses(
        (status = 200, body = ApiResponse<WorkAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_publish_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PublishContentRequest>,
) -> Result<ApiResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_work(&state, id, LifecycleStep::Publish(input)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/works/{id}/unpublish",
    tag = "Portal Works",
    params(("id" = Uuid, Path)),
    request_body = ContentVersionRequest,
    responses(
        (status = 200, body = ApiResponse<WorkAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_unpublish_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ContentVersionRequest>,
) -> Result<ApiResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_work(&state, id, LifecycleStep::Unpublish(input)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/works/{id}/archive",
    tag = "Portal Works",
    params(("id" = Uuid, Path)),
    request_body = ContentVersionRequest,
    responses(
        (status = 200, body = ApiResponse<WorkAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_archive_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ContentVersionRequest>,
) -> Result<ApiResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_work(&state, id, LifecycleStep::Archive(input)).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/works/{id}",
    tag = "Portal Works",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Work deleted"),
        (status = 404)
    )
)]
pub(crate) async fn handle_delete_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-works.delete"])?;
    use_cases::change_work(&state, id, LifecycleStep::Delete).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/portal/works/{id}/restore",
    tag = "Portal Works",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<WorkAdminDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_restore_work(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<WorkAdminDto>, AppError> {
    assert_permissions(&user, &["portal-works.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::change_work(&state, id, LifecycleStep::Restore).await?,
    ))
}
