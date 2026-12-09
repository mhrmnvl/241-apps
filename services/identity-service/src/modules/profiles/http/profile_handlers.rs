use axum::Json;
use axum::extract::{Multipart, State};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;

use crate::modules::profiles::domain::{ProfileWithAvatarResponseDto, UpdateProfileDto};
use crate::modules::profiles::use_cases::{clear_avatar, get_profile, set_avatar, update_profile};
use crate::state::IdentityState;

#[utoipa::path(
    get,
    path = "/profiles/me",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>), (status = 404))
)]
pub async fn get_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(get_profile::execute(&state, uid).await?))
}

#[utoipa::path(
    patch,
    path = "/profiles/me",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    request_body = UpdateProfileDto,
    responses(
        (status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 400),
        (status = 404),
        (status = 409)
    )
)]
pub async fn update_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<UpdateProfileDto>,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(
        update_profile::execute(&state, uid, dto).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/profiles/me/photo",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    responses(
        (status = 201, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 400),
        (status = 503)
    )
)]
pub async fn set_my_photo(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    multipart: Multipart,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::created(
        set_avatar::execute(&state, uid, multipart).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/profiles/me/photo",
    tag = "Profiles",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 503)
    )
)]
pub async fn clear_my_photo(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(clear_avatar::execute(&state, uid).await?))
}
