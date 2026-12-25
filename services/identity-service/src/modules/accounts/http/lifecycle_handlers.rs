use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::accounts::domain::{
    AccountProfileResponseDto, AccountSummaryResponseDto, AssignAccountRoleDto,
    SetAccountActiveDto, UpdateAccountProfileDto, UserPublicResponseDto,
};
use crate::modules::accounts::use_cases::{
    assign_role, deprovision, get_account, set_active, update_profile,
};
use crate::state::IdentityState;

#[utoipa::path(
    get,
    path = "/accounts/{userId}", operation_id = "get_one",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    responses((status = 200, body = ApiResponse<AccountSummaryResponseDto>), (status = 401), (status = 404))
)]
pub async fn handle_get_one(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<AccountSummaryResponseDto>, AppError> {
    Ok(ApiResponse::ok(
        get_account::execute(&state.pool, user_id).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/accounts/{userId}", operation_id = "set_active",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    request_body = SetAccountActiveDto,
    responses((status = 200, body = ApiResponse<UserPublicResponseDto>), (status = 401), (status = 404))
)]
pub async fn handle_set_active(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Path(user_id): Path<Uuid>,
    Json(dto): Json<SetAccountActiveDto>,
) -> Result<ApiResponse<UserPublicResponseDto>, AppError> {
    Ok(ApiResponse::ok(
        set_active::execute(&state.pool, user_id, dto.is_active).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/accounts/{userId}", operation_id = "deprovision",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    responses((status = 204), (status = 401), (status = 404))
)]
pub async fn handle_deprovision(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Path(user_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    deprovision::execute(&state.pool, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    patch,
    path = "/accounts/{userId}/profile", operation_id = "update_profile",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    request_body = UpdateAccountProfileDto,
    responses(
        (status = 200, body = ApiResponse<AccountProfileResponseDto>),
        (status = 400),
        (status = 401),
        (status = 404),
        (status = 409)
    )
)]
pub async fn handle_update_profile(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Path(user_id): Path<Uuid>,
    Json(dto): Json<UpdateAccountProfileDto>,
) -> Result<ApiResponse<AccountProfileResponseDto>, AppError> {
    Ok(ApiResponse::ok(
        update_profile::execute(&state.pool, user_id, &dto).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/accounts/{userId}/roles", operation_id = "assign_role",
    tag = "Accounts",
    security(("provisioning_token" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    request_body = AssignAccountRoleDto,
    responses((status = 204), (status = 401), (status = 404))
)]
pub async fn handle_assign_role(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Path(user_id): Path<Uuid>,
    Json(dto): Json<AssignAccountRoleDto>,
) -> Result<StatusCode, AppError> {
    assign_role::execute(&state.pool, user_id, &dto.role_code).await?;
    Ok(StatusCode::NO_CONTENT)
}
