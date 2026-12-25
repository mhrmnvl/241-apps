use axum::Json;
use axum::extract::State;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;

use crate::modules::school_units::domain::{
    CreateSchoolUnitDto, SchoolUnitDetailResponseDto, SchoolUnitLetterheadResponseDto,
    SchoolUnitProfileResponseDto, UpdateSchoolUnitDto,
};
use crate::modules::school_units::use_cases::{get_letterhead, get_school_profile, manage_unit};
use crate::state::IdentityState;

#[utoipa::path(
    get, path = "/school-units/profile", operation_id = "get_school_unit_profile", tag = "School Unit",
    security(("provisioning_token" = [])),
    responses((status = 200, body = ApiResponse<Option<SchoolUnitProfileResponseDto>>), (status = 401))
)]
pub async fn handle_get_profile(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
) -> Result<ApiResponse<Option<SchoolUnitProfileResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        get_school_profile::execute(&state.pool).await?,
    ))
}

#[utoipa::path(
    get, path = "/school-units/letterhead", operation_id = "get_school_unit_letterhead", tag = "School Unit",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<SchoolUnitLetterheadResponseDto>), (status = 401), (status = 404))
)]
pub async fn handle_get_letterhead(
    State(state): State<IdentityState>,
    _user: AuthenticatedUser,
) -> Result<ApiResponse<SchoolUnitLetterheadResponseDto>, AppError> {
    Ok(ApiResponse::ok(get_letterhead::execute(&state.pool).await?))
}

#[utoipa::path(
    get, path = "/school-units", operation_id = "get_school_unit", tag = "School Unit",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<SchoolUnitDetailResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_get_unit(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<SchoolUnitDetailResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.read"])?;
    Ok(ApiResponse::ok(manage_unit::get(&state.pool).await?))
}

#[utoipa::path(
    post, path = "/school-units", operation_id = "create_school_unit", tag = "School Unit",
    security(("bearer_auth" = [])), request_body = CreateSchoolUnitDto,
    responses((status = 201, body = ApiResponse<SchoolUnitDetailResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn handle_create_unit(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateSchoolUnitDto>,
) -> Result<ApiResponse<SchoolUnitDetailResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.create"])?;
    Ok(ApiResponse::created(
        manage_unit::create(&state.pool, dto).await?,
    ))
}

#[utoipa::path(
    patch, path = "/school-units", operation_id = "update_school_unit", tag = "School Unit",
    security(("bearer_auth" = [])), request_body = UpdateSchoolUnitDto,
    responses((status = 200, body = ApiResponse<SchoolUnitDetailResponseDto>), (status = 401), (status = 403), (status = 404), (status = 409))
)]
pub async fn handle_update_unit(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<UpdateSchoolUnitDto>,
) -> Result<ApiResponse<SchoolUnitDetailResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.update"])?;
    Ok(ApiResponse::ok(
        manage_unit::update(&state.pool, dto).await?,
    ))
}
