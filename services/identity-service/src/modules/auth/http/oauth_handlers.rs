use axum::extract::{Query, State};
use axum::http::header::{LOCATION, SET_COOKIE, USER_AGENT};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;

use crate::modules::auth::domain::{OAuthCallbackQuery, OAuthStartQuery};
use crate::modules::auth::oauth_redirect::{
    OAuthIntent, OAuthRealm, build_callback_url, decode_oauth_state, encode_oauth_state,
    resolve_redirect_origin,
};
use crate::modules::auth::use_cases::oauth_login::{
    ApplicantOAuthResult, execute_applicant_oauth, execute_sso_oauth,
};
use crate::shared::cookies::{app_cookie_name, build_session_cookie, central_cookie_name};
use crate::shared::rate_limit::OptionalPeerIp;
use crate::state::IdentityState;

#[utoipa::path(
    get,
    path = "/auth/google", operation_id = "google_start",
    tag = "Authentication",
    params(
        ("redirect" = Option<String>, Query, description = "Allowed redirect origin"),
        ("intent" = Option<String>, Query, description = "signin or signup")
    ),
    security(()),
    responses(
        (status = 302, description = "Redirects to Google"),
        (status = 503, description = "Google OAuth is not configured")
    )
)]
pub async fn handle_google_start(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Query(query): Query<OAuthStartQuery>,
) -> Response {
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some("google"))
    {
        return resp;
    }
    let (Some(client), Some(g_cfg)) = (&state.google_oauth, &state.config.google_oauth) else {
        return AppError::service_unavailable("GOOGLE_OAUTH_NOT_CONFIGURED").into_response();
    };
    let intent = if query.intent.as_deref() == Some("signup") {
        OAuthIntent::Signup
    } else {
        OAuthIntent::Signin
    };
    let encoded_state =
        resolve_redirect_origin(query.redirect.as_deref(), &g_cfg.redirect_allowlist)
            .map(|origin| encode_oauth_state(&origin, intent, OAuthRealm::Applicant));
    match client.authorize_url(encoded_state.as_deref(), None) {
        Ok(url) => redirect_302(&url, None),
        Err(err) => err.into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/auth/google/callback", operation_id = "google_callback",
    tag = "Authentication",
    params(
        ("code" = Option<String>, Query, description = "OAuth authorization code"),
        ("state" = Option<String>, Query, description = "Encoded OAuth state")
    ),
    security(()),
    responses(
        (status = 302, description = "Redirects back to caller with session cookie"),
        (status = 403, description = "Google Workspace domain not allowed", body = platform_core::error::ErrorEnvelope),
        (status = 503, description = "Google OAuth is not configured")
    )
)]
pub async fn handle_google_callback(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
    Query(query): Query<OAuthCallbackQuery>,
) -> Response {
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some("google/callback"))
    {
        return resp;
    }
    let (Some(client), Some(g_cfg)) = (&state.google_oauth, &state.config.google_oauth) else {
        return AppError::service_unavailable("GOOGLE_OAUTH_NOT_CONFIGURED").into_response();
    };
    let decoded = decode_oauth_state(query.state.as_deref());
    let Some(code) = query.code.as_deref().filter(|c| !c.is_empty()) else {
        if decoded.realm == OAuthRealm::Sso {
            return redirect_302(
                &format!("{}/login?error=google", state.config.sso_accounts_origin),
                None,
            );
        }
        return AppError::unauthorized("GOOGLE_CODE_MISSING").into_response();
    };

    let cb_override = (decoded.realm == OAuthRealm::Sso)
        .then(|| format!("{}/auth/google/callback", state.config.sso_accounts_origin));
    let info = match client.exchange_code(code, cb_override.as_deref()).await {
        Ok(info) => info,
        Err(err) => return err.into_response(),
    };
    let ua = headers.get(USER_AGENT).and_then(|v| v.to_str().ok());
    let ip = state.rate_limiter.client_ip(&headers, peer_ip);

    if decoded.realm == OAuthRealm::Sso {
        return finish_sso_callback(&state, &info, ua, Some(&ip)).await;
    }
    finish_applicant_callback(&state, g_cfg, &info, &decoded, ua, Some(&ip)).await
}

async fn finish_sso_callback(
    state: &IdentityState,
    info: &crate::clients::google_oauth::GoogleUserInfo,
    ua: Option<&str>,
    ip: Option<&str>,
) -> Response {
    let accounts = &state.config.sso_accounts_origin;
    let opened = match execute_sso_oauth(state, info, ua, ip).await {
        Ok(Some(opened)) => opened,
        Ok(None) => return redirect_302(&format!("{accounts}/login?error=google"), None),
        Err(err) => return err.into_response(),
    };
    let is_prod = state.config.is_production();
    let cookie = match build_session_cookie(
        is_prod,
        central_cookie_name(is_prod),
        &opened.token,
        opened.max_age_secs,
    ) {
        Ok(c) => c,
        Err(err) => return err.into_response(),
    };
    redirect_302(&format!("{accounts}/"), Some(cookie))
}

async fn finish_applicant_callback(
    state: &IdentityState,
    g_cfg: &crate::config::GoogleOAuthConfig,
    info: &crate::clients::google_oauth::GoogleUserInfo,
    decoded: &crate::modules::auth::oauth_redirect::DecodedOAuthState,
    ua: Option<&str>,
    ip: Option<&str>,
) -> Response {
    let origin = resolve_redirect_origin(decoded.origin.as_deref(), &g_cfg.redirect_allowlist);
    let result = match execute_applicant_oauth(state, info, decoded.intent, ua, ip).await {
        Ok(res) => res,
        Err(err) => return err.into_response(),
    };
    match result {
        ApplicantOAuthResult::RedirectOnly { outcome } => {
            let loc = build_callback_url(
                origin.as_deref(),
                &g_cfg.success_redirect_url,
                false,
                Some(outcome),
            );
            redirect_302(&loc, None)
        }
        ApplicantOAuthResult::Authenticated {
            refresh_token,
            refresh_max_age_secs,
            profile_incomplete,
            outcome,
        } => {
            let is_prod = state.config.is_production();
            let cookie = match build_session_cookie(
                is_prod,
                app_cookie_name(is_prod),
                &refresh_token,
                refresh_max_age_secs,
            ) {
                Ok(c) => c,
                Err(err) => return err.into_response(),
            };
            let loc = build_callback_url(
                origin.as_deref(),
                &g_cfg.success_redirect_url,
                profile_incomplete,
                outcome,
            );
            redirect_302(&loc, Some(cookie))
        }
    }
}

pub fn redirect_302(location: &str, cookie: Option<HeaderValue>) -> Response {
    let mut resp = StatusCode::FOUND.into_response();
    if let Ok(val) = HeaderValue::from_str(location) {
        resp.headers_mut().insert(LOCATION, val);
    }
    if let Some(c) = cookie {
        resp.headers_mut().append(SET_COOKIE, c);
    }
    resp
}
