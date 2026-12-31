use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::EmployeeMessageAdminDto;
use super::super::use_cases;
use crate::shared::content::lifecycle::{
    ContentVersionRequest, LifecycleStep, PublishContentRequest,
};
use crate::state::PortalState;

#[utoipa::path(
    post,
    path = "/portal/employee-messages/{id}/publish",
    tag = "Portal Employee Messages",
    params(("id" = Uuid, Path)),
    request_body = PublishContentRequest,
    responses(
        (status = 200, body = ApiResponse<EmployeeMessageAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_publish_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PublishContentRequest>,
) -> Result<ApiResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_message(&state, id, LifecycleStep::Publish(input)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/employee-messages/{id}/unpublish",
    tag = "Portal Employee Messages",
    params(("id" = Uuid, Path)),
    request_body = ContentVersionRequest,
    responses(
        (status = 200, body = ApiResponse<EmployeeMessageAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_unpublish_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ContentVersionRequest>,
) -> Result<ApiResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_message(&state, id, LifecycleStep::Unpublish(input)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/portal/employee-messages/{id}/archive",
    tag = "Portal Employee Messages",
    params(("id" = Uuid, Path)),
    request_body = ContentVersionRequest,
    responses(
        (status = 200, body = ApiResponse<EmployeeMessageAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_archive_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ContentVersionRequest>,
) -> Result<ApiResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.publish"])?;
    Ok(ApiResponse::ok(
        use_cases::change_message(&state, id, LifecycleStep::Archive(input)).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/portal/employee-messages/{id}",
    tag = "Portal Employee Messages",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Employee message deleted"),
        (status = 404)
    )
)]
pub(crate) async fn handle_delete_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["portal-employee-messages.delete"])?;
    use_cases::change_message(&state, id, LifecycleStep::Delete).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/portal/employee-messages/{id}/restore",
    tag = "Portal Employee Messages",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EmployeeMessageAdminDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_restore_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::change_message(&state, id, LifecycleStep::Restore).await?,
    ))
}
