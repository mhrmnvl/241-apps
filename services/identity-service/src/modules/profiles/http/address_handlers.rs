use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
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
    operation_id = "list_my_addresses",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<ProfileAddressResponseDto>>))
)]
pub async fn handle_list_mine(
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
    operation_id = "add_my_address",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    request_body = CreateAddressDto,
    responses((status = 201, body = ApiResponse<ProfileAddressResponseDto>), (status = 400))
)]
pub async fn handle_add_mine(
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
pub async fn handle_update_mine(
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
    operation_id = "remove_my_address",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    params(("addressId" = Uuid, Path, description = "Address UUID")),
    responses((status = 204), (status = 404))
)]
pub async fn handle_remove_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(address_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let uid = user.user_uuid()?;
    manage_addresses::remove(&state.pool, uid, address_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/profiles/{userId}/addresses",
    operation_id = "list_user_addresses",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    responses((status = 200, body = ApiResponse<Vec<ProfileAddressResponseDto>>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_list_for_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<ProfileAddressResponseDto>>, AppError> {
    assert_permissions(&user, &["users.read"])?;
    Ok(ApiResponse::ok(
        manage_addresses::list(&state.pool, user_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/profiles/{userId}/addresses",
    operation_id = "add_user_address",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    request_body = CreateAddressDto,
    responses((status = 201, body = ApiResponse<ProfileAddressResponseDto>), (status = 400), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_add_for_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(user_id): Path<Uuid>,
    Json(dto): Json<CreateAddressDto>,
) -> Result<ApiResponse<ProfileAddressResponseDto>, AppError> {
    assert_permissions(&user, &["users.update"])?;
    Ok(ApiResponse::created(
        manage_addresses::add(&state.pool, user_id, dto).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/profiles/{userId}/addresses/{addressId}",
    operation_id = "update_user_address",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    params(
        ("userId" = Uuid, Path, description = "User UUID"),
        ("addressId" = Uuid, Path, description = "Address UUID")
    ),
    request_body = UpdateAddressDto,
    responses((status = 200, body = ApiResponse<ProfileAddressResponseDto>), (status = 400), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_update_for_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path((user_id, address_id)): Path<(Uuid, Uuid)>,
    Json(dto): Json<UpdateAddressDto>,
) -> Result<ApiResponse<ProfileAddressResponseDto>, AppError> {
    assert_permissions(&user, &["users.update"])?;
    Ok(ApiResponse::ok(
        manage_addresses::update(&state.pool, user_id, address_id, dto).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/profiles/{userId}/addresses/{addressId}",
    operation_id = "remove_user_address",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    params(
        ("userId" = Uuid, Path, description = "User UUID"),
        ("addressId" = Uuid, Path, description = "Address UUID")
    ),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_remove_for_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path((user_id, address_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["users.update"])?;
    manage_addresses::remove(&state.pool, user_id, address_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
