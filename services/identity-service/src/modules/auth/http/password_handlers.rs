use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::auth::domain::{
    AuthPasswordResetRequestResponseDto, AuthResultResponseDto, ChangePasswordDto,
    ForgotPasswordDto, ResetPasswordDto,
};
use crate::modules::auth::use_cases::{change_password, forgot_password, reset_password};
use crate::shared::rate_limit::{OptionalPeerIp, auth_secret_subject};
use crate::state::IdentityState;

#[utoipa::path(
    post,
    path = "/auth/change-password", operation_id = "change_password",
    tag = "Authentication",
    security(("bearer_auth" = [])),
    request_body = ChangePasswordDto,
    responses(
        (status = 200, body = ApiResponse<AuthResultResponseDto>),
        (status = 400),
        (status = 401)
    )
)]
pub async fn handle_change_password(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<ChangePasswordDto>,
) -> Result<ApiResponse<AuthResultResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    let sid = Uuid::parse_str(&user.session_id)
        .map_err(|_| AppError::unauthorized("INVALID_SESSION_ID"))?;
    change_password::execute(&state, uid, sid, &dto).await?;
    Ok(ApiResponse::ok(AuthResultResponseDto {
        success: true,
        message: "Password changed successfully".to_owned(),
    }))
}

#[utoipa::path(
    post,
    path = "/auth/forgot-password", operation_id = "forgot_password",
    tag = "Authentication",
    request_body = ForgotPasswordDto,
    responses(
        (status = 200, body = ApiResponse<AuthPasswordResetRequestResponseDto>),
        (status = 429)
    )
)]
pub async fn handle_forgot_password(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(dto): Json<ForgotPasswordDto>,
) -> Response {
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&dto.login))
    {
        return resp;
    }
    match forgot_password::execute(&state, &dto.login).await {
        Ok(res) => ApiResponse::ok(res).into_response(),
        Err(err) => err.into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/auth/reset-password", operation_id = "reset_password",
    tag = "Authentication",
    request_body = ResetPasswordDto,
    responses(
        (status = 200, body = ApiResponse<AuthResultResponseDto>),
        (status = 400),
        (status = 429)
    )
)]
pub async fn handle_reset_password(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(dto): Json<ResetPasswordDto>,
) -> Response {
    let subj = auth_secret_subject(&dto.token);
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&subj))
    {
        return resp;
    }
    match reset_password::execute(&state, &dto).await {
        Ok(()) => ApiResponse::ok(AuthResultResponseDto {
            success: true,
            message: "Password reset successfully".to_owned(),
        })
        .into_response(),
        Err(err) => err.into_response(),
    }
}
