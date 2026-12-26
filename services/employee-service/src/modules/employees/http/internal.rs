use axum::Json;
use axum::extract::{Path, State};
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;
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
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<EmployeePublicSummaryDto>),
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
    path = "/employees/directory",
    tag = "Employees Internal",
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<EmployeeDirectoryDto>>),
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
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<EmployeeRefDto>>),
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
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<EmployeeNumbersDto>),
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
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<EmployeeIdByUserDto>),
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
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<EmployeeExistsDto>),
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
