use axum::Json;
use axum::extract::{Path, Query, State};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{
    CreateEmployeeMessageRequest, EmployeeMessageAdminDto, EmployeeMessageListQuery,
    MessageEmployeeDto, UpdateEmployeeMessageRequest,
};
use super::super::use_cases;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/employee-messages",
    tag = "Portal Employee Messages",
    params(EmployeeMessageListQuery),
    responses(
        (status = 200, body = PaginatedResponse<EmployeeMessageAdminDto>),
    )
)]
pub(crate) async fn handle_list_employee_messages(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Query(query): Query<EmployeeMessageListQuery>,
) -> Result<PaginatedResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.read"])?;
    use_cases::list_messages(&state, query).await
}

#[utoipa::path(
    get,
    path = "/portal/employee-messages/employees",
    tag = "Portal Employee Messages",
    responses(
        (status = 200, body = ApiResponse<Vec<MessageEmployeeDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_list_message_employees(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<MessageEmployeeDto>>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.read"])?;
    Ok(ApiResponse::ok(use_cases::list_employees(&state).await?))
}

#[utoipa::path(
    get,
    path = "/portal/employee-messages/{id}",
    tag = "Portal Employee Messages",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EmployeeMessageAdminDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.read"])?;
    Ok(ApiResponse::ok(use_cases::get_message(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/portal/employee-messages",
    tag = "Portal Employee Messages",
    request_body = CreateEmployeeMessageRequest,
    responses(
        (status = 201, body = ApiResponse<EmployeeMessageAdminDto>),
    )
)]
pub(crate) async fn handle_create_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Json(input): Json<CreateEmployeeMessageRequest>,
) -> Result<ApiResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create_message(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/portal/employee-messages/{id}",
    tag = "Portal Employee Messages",
    params(("id" = Uuid, Path)),
    request_body = UpdateEmployeeMessageRequest,
    responses(
        (status = 200, body = ApiResponse<EmployeeMessageAdminDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_update_employee_message(
    user: AuthenticatedUser,
    State(state): State<PortalState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateEmployeeMessageRequest>,
) -> Result<ApiResponse<EmployeeMessageAdminDto>, AppError> {
    assert_permissions(&user, &["portal-employee-messages.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update_message(&state, id, input).await?,
    ))
}
