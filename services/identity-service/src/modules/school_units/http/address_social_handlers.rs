use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::profiles::address_policy::{CreateAddressDto, UpdateAddressDto};
use crate::modules::school_units::sub_domain::{
    CreateSchoolUnitSocialMediaDto, SchoolUnitAddressResponseDto,
    SchoolUnitSocialMediaItemResponseDto, UpdateSchoolUnitSocialMediaDto,
};
use crate::modules::school_units::use_cases::{manage_address, manage_social_media};
use crate::state::IdentityState;

#[utoipa::path(
    get, path = "/school-unit-addresses", operation_id = "get_school_unit_address", tag = "School Unit Addresses",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Option<SchoolUnitAddressResponseDto>>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_get_address(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<Option<SchoolUnitAddressResponseDto>>, AppError> {
    assert_permissions(&user, &["school-units.read"])?;
    Ok(ApiResponse::ok(manage_address::get(&state.pool).await?))
}

#[utoipa::path(
    post, path = "/school-unit-addresses", operation_id = "create_school_unit_address", tag = "School Unit Addresses",
    security(("bearer_auth" = [])), request_body = CreateAddressDto,
    responses((status = 201, body = ApiResponse<SchoolUnitAddressResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn handle_create_address(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateAddressDto>,
) -> Result<ApiResponse<SchoolUnitAddressResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.create"])?;
    Ok(ApiResponse::created(
        manage_address::create(&state.pool, dto).await?,
    ))
}

#[utoipa::path(
    patch, path = "/school-unit-addresses", operation_id = "update_school_unit_address", tag = "School Unit Addresses",
    security(("bearer_auth" = [])), request_body = UpdateAddressDto,
    responses((status = 200, body = ApiResponse<SchoolUnitAddressResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_update_address(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<UpdateAddressDto>,
) -> Result<ApiResponse<SchoolUnitAddressResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.update"])?;
    Ok(ApiResponse::ok(
        manage_address::update(&state.pool, dto).await?,
    ))
}

#[utoipa::path(
    delete, path = "/school-unit-addresses", operation_id = "delete_school_unit_address", tag = "School Unit Addresses",
    security(("bearer_auth" = [])),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_delete_address(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["school-units.delete"])?;
    manage_address::remove(&state.pool).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get, path = "/school-unit-social-medias", operation_id = "list_school_unit_social_medias", tag = "School Unit Social Media",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<SchoolUnitSocialMediaItemResponseDto>>), (status = 401), (status = 403))
)]
pub async fn handle_list_socials(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<SchoolUnitSocialMediaItemResponseDto>>, AppError> {
    assert_permissions(&user, &["school-units.read"])?;
    Ok(ApiResponse::ok(
        manage_social_media::list(&state.pool).await?,
    ))
}

#[utoipa::path(
    post, path = "/school-unit-social-medias", operation_id = "create_school_unit_social_media", tag = "School Unit Social Media",
    security(("bearer_auth" = [])), request_body = CreateSchoolUnitSocialMediaDto,
    responses((status = 201, body = ApiResponse<SchoolUnitSocialMediaItemResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn handle_create_social(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateSchoolUnitSocialMediaDto>,
) -> Result<ApiResponse<SchoolUnitSocialMediaItemResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.create"])?;
    Ok(ApiResponse::created(
        manage_social_media::create(&state.pool, &dto).await?,
    ))
}

#[utoipa::path(
    patch, path = "/school-unit-social-medias/{id}", operation_id = "update_school_unit_social_media", tag = "School Unit Social Media",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Social media link UUID")),
    request_body = UpdateSchoolUnitSocialMediaDto,
    responses((status = 200, body = ApiResponse<SchoolUnitSocialMediaItemResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_update_social(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateSchoolUnitSocialMediaDto>,
) -> Result<ApiResponse<SchoolUnitSocialMediaItemResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.update"])?;
    Ok(ApiResponse::ok(
        manage_social_media::update(&state.pool, id, &dto).await?,
    ))
}

#[utoipa::path(
    delete, path = "/school-unit-social-medias/{id}", operation_id = "delete_school_unit_social_media", tag = "School Unit Social Media",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Social media link UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_delete_social(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["school-units.delete"])?;
    manage_social_media::remove(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
