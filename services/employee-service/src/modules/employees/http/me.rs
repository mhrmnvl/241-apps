use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{
    EmployeeAccountStatusDto, EmployeeDto, EmployeeSummaryDto, ProfileResponseDto, READ_PERSONAL,
    UpdateEmployeeProfileInput,
};
use super::super::use_cases;
use super::dto::ToggleActiveQuery;
use crate::state::EmployeeState;

#[utoipa::path(
    get,
    path = "/employees/me",
    tag = "Employees",
    responses(
        (status = 200, body = ApiResponse<EmployeeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_employee(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
) -> Result<ApiResponse<EmployeeDto>, AppError> {
    assert_permissions(&user, &["employees.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::get::by_user_id(&state, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/employees/summary",
    tag = "Employees",
    responses(
        (status = 200, body = ApiResponse<EmployeeSummaryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_employee_summary(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
) -> Result<ApiResponse<EmployeeSummaryDto>, AppError> {
    assert_permissions(&user, &["employees.read"])?;
    Ok(ApiResponse::ok(
        use_cases::summary::execute(&state.pool).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/employees/{id}/profile",
    tag = "Employees",
    params(("id" = Uuid, Path)),
    request_body = UpdateEmployeeProfileInput,
    responses(
        (status = 200, body = ApiResponse<ProfileResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_employee_profile(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateEmployeeProfileInput>,
) -> Result<ApiResponse<ProfileResponseDto>, AppError> {
    assert_permissions(&user, &["employees.update", READ_PERSONAL])?;
    Ok(ApiResponse::ok(
        use_cases::profile::execute(&state, id, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/employees/{id}/toggle-active",
    tag = "Employees",
    params(
        ("id" = Uuid, Path),
        ToggleActiveQuery
    ),
    responses(
        (status = 200, body = ApiResponse<EmployeeAccountStatusDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_toggle_employee_active(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ToggleActiveQuery>,
) -> Result<ApiResponse<EmployeeAccountStatusDto>, AppError> {
    assert_permissions(&user, &["employees.update"])?;
    Ok(ApiResponse::ok(
        use_cases::toggle_active::execute(&state, id, query.is_active).await?,
    ))
}
