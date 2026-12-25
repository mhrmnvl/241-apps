use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::response::ApiResponse;

use crate::modules::auth::native_domain::{
    NativeAuthResponseDto, NativeLoginDto, NativeLogoutDto, NativeRefreshDto,
};
use crate::modules::auth::use_cases::native_auth;
use crate::shared::rate_limit::{OptionalPeerIp, auth_secret_subject};
use crate::state::IdentityState;

#[utoipa::path(
    post,
    path = "/auth/native/login",
    operation_id = "native_login",
    tag = "Native Authentication",
    request_body = NativeLoginDto,
    security(()),
    responses(
        (status = 200, body = ApiResponse<NativeAuthResponseDto>),
        (status = 400),
        (status = 401),
        (status = 403),
        (status = 429, body = platform_core::error::ErrorEnvelope)
    )
)]
pub async fn handle_native_login(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(dto): Json<NativeLoginDto>,
) -> Response {
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&dto.login))
    {
        return resp;
    }
    let ip = state.rate_limiter.client_ip(&headers, peer_ip);
    match native_auth::login(&state, &dto, Some(&ip)).await {
        Ok(body) => ApiResponse::ok(body).into_response(),
        Err(err) => err.into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/auth/native/refresh",
    operation_id = "native_refresh",
    tag = "Native Authentication",
    request_body = NativeRefreshDto,
    security(()),
    responses(
        (status = 200, body = ApiResponse<NativeAuthResponseDto>),
        (status = 400),
        (status = 401),
        (status = 429)
    )
)]
pub async fn handle_native_refresh(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(dto): Json<NativeRefreshDto>,
) -> Response {
    let subject = auth_secret_subject(&dto.refresh_token);
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&subject))
    {
        return resp;
    }
    match native_auth::refresh(&state, &dto).await {
        Ok(body) => ApiResponse::ok(body).into_response(),
        Err(err) => err.into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/auth/native/logout",
    operation_id = "native_logout",
    tag = "Native Authentication",
    request_body = NativeLogoutDto,
    security(()),
    responses((status = 204), (status = 429))
)]
pub async fn handle_native_logout(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(dto): Json<NativeLogoutDto>,
) -> Response {
    let subject = auth_secret_subject(&dto.refresh_token);
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&subject))
    {
        return resp;
    }
    match native_auth::logout(&state, &dto).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => err.into_response(),
    }
}
