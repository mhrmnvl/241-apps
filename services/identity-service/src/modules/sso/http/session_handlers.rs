use axum::Json;
use axum::extract::State;
use axum::http::header::{SET_COOKIE, USER_AGENT};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;
use platform_core::response::ApiResponse;

use crate::modules::auth::domain::LoginDto;
use crate::modules::sso::domain::{SsoExchangeDto, SsoExchangeResponseDto};
use crate::modules::sso::use_cases::{sso_exchange, sso_login};
use crate::shared::cookies::{app_cookie_name, build_session_cookie, central_cookie_name};
use crate::shared::rate_limit::{OptionalPeerIp, auth_secret_subject};
use crate::state::IdentityState;

#[utoipa::path(
    post,
    path = "/sso/login",
    operation_id = "sso_login",
    tag = "Single sign-on",
    request_body = LoginDto,
    security(()),
    responses((status = 204), (status = 401), (status = 403), (status = 429, body = platform_core::error::ErrorEnvelope))
)]
pub async fn handle_login(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(dto): Json<LoginDto>,
) -> Response {
    if let Err(err) = state.same_origin.check(&headers) {
        return err.into_response();
    }
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&dto.login))
    {
        return resp;
    }
    let ua = headers.get(USER_AGENT).and_then(|v| v.to_str().ok());
    let ip = state.rate_limiter.client_ip(&headers, peer_ip);
    match sso_login::execute(&state, &dto, ua, Some(&ip)).await {
        Ok(o) => {
            let is_prod = state.config.is_production();
            with_cookie(
                StatusCode::NO_CONTENT.into_response(),
                build_session_cookie(
                    is_prod,
                    central_cookie_name(is_prod),
                    &o.token,
                    o.max_age_secs,
                ),
            )
        }
        Err(err) => err.into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/sso/exchange", operation_id = "exchange",
    tag = "Single sign-on",
    request_body = SsoExchangeDto,
    security(()),
    responses((status = 200, body = ApiResponse<SsoExchangeResponseDto>), (status = 400))
)]
pub async fn handle_exchange(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Json(dto): Json<SsoExchangeDto>,
) -> Response {
    if let Err(err) = state.same_origin.check(&headers) {
        return err.into_response();
    }
    let subj = auth_secret_subject(&dto.code);
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&subj))
    {
        return resp;
    }
    let ua = headers.get(USER_AGENT).and_then(|v| v.to_str().ok());
    let ip = state.rate_limiter.client_ip(&headers, peer_ip);
    match sso_exchange::execute(&state, &dto, ua, Some(&ip)).await {
        Ok(o) => {
            let is_prod = state.config.is_production();
            with_cookie(
                ApiResponse::ok(o.response).into_response(),
                build_session_cookie(
                    is_prod,
                    app_cookie_name(is_prod),
                    &o.refresh_token,
                    o.refresh_max_age_secs,
                ),
            )
        }
        Err(err) => err.into_response(),
    }
}

fn with_cookie(mut resp: Response, cookie: Result<HeaderValue, AppError>) -> Response {
    match cookie {
        Ok(c) => {
            resp.headers_mut().append(SET_COOKIE, c);
            resp
        }
        Err(err) => err.into_response(),
    }
}
