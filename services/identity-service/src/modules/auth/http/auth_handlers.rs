use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::{SET_COOKIE, USER_AGENT};
use axum::response::{IntoResponse, Response};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::auth::domain::{
    AuthIntrospectionResponseDto, AuthLoginResponseDto, AuthMeResponseDto, AuthMessageResponseDto,
    AuthRefreshResponseDto, IntrospectTokenDto, LoginDto,
};
use crate::modules::auth::use_cases::{get_me, introspect, login, logout, refresh};
use crate::shared::cookies::{
    app_cookie_name, build_clear_cookie, build_session_cookie, central_cookie_name, read_cookie,
};
use crate::shared::rate_limit::{OptionalPeerIp, auth_secret_subject};
use crate::state::IdentityState;

#[utoipa::path(
    post,
    path = "/auth/login", operation_id = "login",
    tag = "Authentication",
    request_body = LoginDto,
    responses(
        (status = 200, body = ApiResponse<AuthLoginResponseDto>),
        (status = 401),
        (status = 403),
        (status = 429, body = platform_core::error::ErrorEnvelope)
    )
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
    let output = match login::execute(&state, &dto, ua, Some(&ip)).await {
        Ok(out) => out,
        Err(err) => return err.into_response(),
    };
    let is_prod = state.config.is_production();
    let cookie = match build_session_cookie(
        is_prod,
        app_cookie_name(is_prod),
        &output.refresh_token,
        output.refresh_max_age_secs,
    ) {
        Ok(val) => val,
        Err(err) => return err.into_response(),
    };
    let mut resp = ApiResponse::ok(output.response).into_response();
    resp.headers_mut().append(SET_COOKIE, cookie);
    resp
}

#[utoipa::path(
    post,
    path = "/auth/refresh", operation_id = "refresh",
    tag = "Authentication",
    responses(
        (status = 200, body = ApiResponse<AuthRefreshResponseDto>),
        (status = 401)
    )
)]
pub async fn handle_refresh(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
) -> Response {
    if let Err(err) = state.same_origin.check(&headers) {
        return err.into_response();
    }
    let is_prod = state.config.is_production();
    let Some(raw_token) = read_cookie(&headers, app_cookie_name(is_prod)) else {
        return AppError::unauthorized("SESSION_EXPIRED").into_response();
    };
    let subj = auth_secret_subject(&raw_token);
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some(&subj))
    {
        return resp;
    }
    let output = match refresh::execute_refresh(&state, &raw_token, false).await {
        Ok(out) => out,
        Err(err) => return err.into_response(),
    };
    let mut resp = ApiResponse::ok(output.response).into_response();
    if let (Some(tok), Some(max_age)) = (output.refresh_token, output.refresh_max_age_secs)
        && let Ok(cookie) = build_session_cookie(is_prod, app_cookie_name(is_prod), &tok, max_age)
    {
        resp.headers_mut().append(SET_COOKIE, cookie);
    }
    resp
}

#[utoipa::path(
    post,
    path = "/auth/logout", operation_id = "logout",
    tag = "Authentication",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, body = ApiResponse<AuthMessageResponseDto>),
        (status = 401)
    )
)]
pub async fn handle_logout(
    State(state): State<IdentityState>,
    headers: HeaderMap,
    user: AuthenticatedUser,
) -> Result<Response, AppError> {
    state.same_origin.check(&headers)?;
    let session_id = Uuid::parse_str(&user.session_id)
        .map_err(|_| AppError::unauthorized("INVALID_SESSION_ID"))?;
    logout::revoke_session_family_by_id(&state.pool, session_id).await?;
    let is_prod = state.config.is_production();
    let mut resp = ApiResponse::ok(AuthMessageResponseDto {
        message: "Logged out successfully".to_owned(),
    })
    .into_response();
    resp.headers_mut().append(
        SET_COOKIE,
        build_clear_cookie(is_prod, app_cookie_name(is_prod))?,
    );
    resp.headers_mut().append(
        SET_COOKIE,
        build_clear_cookie(is_prod, central_cookie_name(is_prod))?,
    );
    Ok(resp)
}

#[utoipa::path(
    get,
    path = "/auth/me", operation_id = "get_me",
    tag = "Authentication",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, body = ApiResponse<AuthMeResponseDto>),
        (status = 401)
    )
)]
pub async fn handle_get_me(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<AuthMeResponseDto>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(get_me::execute(&state, uid).await?))
}

#[utoipa::path(
    post,
    path = "/auth/introspect", operation_id = "introspect",
    tag = "Authentication",
    security(("provisioning_token" = [])),
    request_body = IntrospectTokenDto,
    responses(
        (status = 200, body = ApiResponse<AuthIntrospectionResponseDto>),
        (status = 401)
    )
)]
pub async fn handle_introspect(
    State(state): State<IdentityState>,
    _prov: ProvisioningToken,
    Json(dto): Json<IntrospectTokenDto>,
) -> Result<ApiResponse<AuthIntrospectionResponseDto>, AppError> {
    Ok(ApiResponse::ok(
        introspect::execute(&state, &dto.token).await?,
    ))
}
