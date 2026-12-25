use axum::Json;
use axum::extract::{Path, State};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::domain::{
    EmployeeDirectoryDto, EmployeeExistsDto, EmployeeIdByUserDto, EmployeeIdsInput,
    EmployeeNumbersDto, EmployeePublicSummaryDto, EmployeeRefDto,
};
use super::super::use_cases;
use crate::state::EmployeeState;

#[utoipa::path(
    get,
    path = "/employees/public-summary",
    tag = "Employees Internal",
    responses(
        (status = 200, body = ApiResponse<EmployeePublicSummaryDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_public_summary(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
) -> Result<ApiResponse<EmployeePublicSummaryDto>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::public_summary::execute(&state.pool).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/employees/roster",
    tag = "Employees Internal",
    responses(
        (status = 200, body = ApiResponse<Vec<Uuid>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_roster(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
) -> Result<ApiResponse<Vec<Uuid>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::internal::roster(&state.pool).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/employees/directory",
    tag = "Employees Internal",
    responses(
        (status = 200, body = ApiResponse<Vec<EmployeeDirectoryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_directory(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
) -> Result<ApiResponse<Vec<EmployeeDirectoryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::internal::directory(&state.pool).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/employees/by-ids",
    tag = "Employees Internal",
    request_body = EmployeeIdsInput,
    responses(
        (status = 200, body = ApiResponse<Vec<EmployeeRefDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_ids(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
    Json(input): Json<EmployeeIdsInput>,
) -> Result<ApiResponse<Vec<EmployeeRefDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::internal::by_ids(&state.pool, &input.ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/employees/by-user/{userId}/numbers",
    tag = "Employees Internal",
    params(("userId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EmployeeNumbersDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_numbers_by_user(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<EmployeeNumbersDto>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::internal::numbers_by_user(&state.pool, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/employees/by-user/{userId}",
    tag = "Employees Internal",
    params(("userId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EmployeeIdByUserDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_user(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<EmployeeIdByUserDto>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::internal::by_user(&state.pool, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/employees/{id}/exists",
    tag = "Employees Internal",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EmployeeExistsDto>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_exists(
    _token: ProvisioningToken,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<EmployeeExistsDto>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::internal::exists(&state.pool, id).await?,
    ))
}
