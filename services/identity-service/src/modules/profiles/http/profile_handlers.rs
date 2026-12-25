use axum::Json;
use axum::extract::{Multipart, Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::multipart::UploadFileForm;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::profiles::domain::{ProfileWithAvatarResponseDto, UpdateProfileDto};
use crate::modules::profiles::use_cases::{clear_avatar, get_profile, set_avatar, update_profile};
use crate::state::IdentityState;

#[utoipa::path(
    get,
    path = "/profiles/me",
    operation_id = "get_my_profile",
    tag = "Profiles",
    security(("bearer_auth" = [])),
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
    security(("bearer_auth" = [])),
    request_body = UpdateProfileDto,
    responses(
        (status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 400),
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
    security(("bearer_auth" = [])),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 400),
        (status = 503)
    )
)]
pub async fn handle_set_my_photo(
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
    operation_id = "clear_my_photo",
    tag = "Profiles",
    security(("bearer_auth" = [])),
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
    security(("bearer_auth" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    responses((status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>), (status = 401), (status = 403), (status = 404))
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
    security(("bearer_auth" = [])),
    params(("userId" = Uuid, Path, description = "User UUID")),
    request_body = UpdateProfileDto,
    responses(
        (status = 200, body = ApiResponse<ProfileWithAvatarResponseDto>),
        (status = 400),
        (status = 401),
        (status = 403),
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
