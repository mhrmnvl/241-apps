use axum::Json;
use axum::extract::{Multipart, Path, State};
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::multipart::UploadFileForm;
use service_kit::multipart::read_single_file;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use crate::modules::profiles::domain::{ProfileWithAvatarResponseDto, UpdateProfileDto};
use crate::modules::profiles::use_cases::{clear_avatar, get_profile, set_avatar, update_profile};
use crate::shared::upload::MAX_AVATAR_BYTES;
use crate::state::IdentityState;

#[utoipa::path(
    get,
    path = "/profiles/me",
    operation_id = "get_my_profile",
    tag = "Profiles",
    responses((status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>), (status = 404))
)]
pub async fn handle_get_mine(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(get_profile::execute(&state, uid).await?))
}

#[utoipa::path(
    patch,
    path = "/profiles/me",
    operation_id = "update_my_profile",
    tag = "Profiles",
    request_body = UpdateProfileDto,
    responses(
        (status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 404),
        (status = 409)
    )
)]
pub async fn handle_update_mine(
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
    operation_id = "set_my_photo",
    tag = "Profiles",
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 503)
    )
)]
pub async fn handle_set_my_photo(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    multipart: Multipart,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    let file = read_single_file(multipart, "file", "avatar.bin")
        .await
        .map_err(|failure| failure.into_error(MAX_AVATAR_BYTES))?;
    Ok(ApiResponse::created(
        set_avatar::execute(&state, uid, &file.name, file.bytes).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/profiles/me/photo",
    operation_id = "clear_my_photo",
    tag = "Profiles",
    responses(
        (status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 503)
    )
)]
pub async fn handle_clear_my_photo(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(clear_avatar::execute(&state, uid).await?))
}

#[utoipa::path(
    get,
    path = "/profiles/{userId}",
    operation_id = "get_user_profile",
    tag = "Profiles",
    params(("userId" = Uuid, Path, description = "User UUID")),
    responses((status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>), (status = 404))
)]
pub async fn handle_get_by_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    assert_permissions(&user, &["users.read"])?;
    Ok(ApiResponse::ok(
        get_profile::execute(&state, user_id).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/profiles/{userId}",
    operation_id = "update_user_profile",
    tag = "Profiles",
    params(("userId" = Uuid, Path, description = "User UUID")),
    request_body = UpdateProfileDto,
    responses(
        (status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 404),
        (status = 409)
    )
)]
pub async fn handle_update_by_user(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(user_id): Path<Uuid>,
    Json(dto): Json<UpdateProfileDto>,
) -> Result<ApiResponse<ProfileWithAvatarResponseDto>, AppError> {
    assert_permissions(&user, &["users.update"])?;
    Ok(ApiResponse::ok(
        update_profile::execute(&state, user_id, dto).await?,
    ))
}
