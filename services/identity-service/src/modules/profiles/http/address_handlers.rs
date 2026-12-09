use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::profiles::address_policy::{
    CreateAddressDto, ProfileAddressResponseDto, UpdateAddressDto,
};
use crate::modules::profiles::use_cases::manage_addresses;
use crate::state::IdentityState;

#[utoipa::path(
    get,
    path = "/profiles/me/addresses",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<ProfileAddressResponseDto>>))
)]
pub async fn list_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<ProfileAddressResponseDto>>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(
        manage_addresses::list(&state.pool, uid).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/profiles/me/addresses",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    request_body = CreateAddressDto,
    responses((status = 201, body = ApiResponse<ProfileAddressResponseDto>), (status = 400))
)]
pub async fn add_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateAddressDto>,
) -> Result<ApiResponse<ProfileAddressResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::created(
        manage_addresses::add(&state.pool, uid, dto).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/profiles/me/addresses/{addressId}",
    operation_id = "update_my_address",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    params(("addressId" = Uuid, Path, description = "Address UUID")),
    request_body = UpdateAddressDto,
    responses((status = 200, body = ApiResponse<ProfileAddressResponseDto>), (status = 400), (status = 404))
)]
pub async fn update_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(address_id): Path<Uuid>,
    Json(dto): Json<UpdateAddressDto>,
) -> Result<ApiResponse<ProfileAddressResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(
        manage_addresses::update(&state.pool, uid, address_id, dto).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/profiles/me/addresses/{addressId}",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    params(("addressId" = Uuid, Path, description = "Address UUID")),
    responses((status = 204), (status = 404))
)]
pub async fn remove_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(address_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let uid = user.user_uuid()?;
    manage_addresses::remove(&state.pool, uid, address_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
