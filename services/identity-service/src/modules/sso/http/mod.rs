pub mod session_handlers;

use axum::Router;
use axum::extract::{OriginalUri, Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;

use crate::modules::auth::http::oauth_handlers::redirect_302;
use crate::modules::auth::oauth_redirect::{OAuthIntent, OAuthRealm, encode_oauth_state};
use crate::modules::sso::domain::{SsoAccountsQuery, SsoAppResponseDto, SsoAuthorizeQuery};
use crate::modules::sso::policy::safe_relative_path;
use crate::modules::sso::use_cases::{list_sso_apps, sso_authorize};
use crate::shared::cookies::{central_cookie_name, read_cookie};
use crate::shared::rate_limit::OptionalPeerIp;
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/sso/login", post(session_handlers::handle_login))
        .route("/sso/google", get(handle_google))
        .route("/sso/start", get(handle_start))
        .route("/sso/authorize", get(handle_authorize))
        .route("/sso/accounts", get(handle_accounts))
        .route("/sso/exchange", post(session_handlers::handle_exchange))
        .route("/sso/apps", get(handle_apps))
}

#[utoipa::path(
    get,
    path = "/sso/google", operation_id = "google",
    tag = "Single sign-on",
    security(()),
    responses((status = 302), (status = 503))
)]
pub async fn handle_google(
    State(state): State<IdentityState>,
    OptionalPeerIp(peer_ip): OptionalPeerIp,
    headers: HeaderMap,
) -> Response {
    if let Err(resp) = state
        .rate_limiter
        .check_auth(&headers, peer_ip, Some("sso/google"))
    {
        return resp;
    }
    let Some(client) = &state.google_oauth else {
        return AppError::service_unavailable("GOOGLE_OAUTH_NOT_CONFIGURED").into_response();
    };
    let accounts = &state.config.sso_accounts_origin;
    let encoded = encode_oauth_state(accounts, OAuthIntent::Signin, OAuthRealm::Sso);
    let cb = format!("{accounts}/auth/google/callback");
    match client.authorize_url(Some(&encoded), Some(&cb)) {
        Ok(url) => redirect_302(&url, None),
        Err(err) => err.into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/sso/start", operation_id = "start",
    tag = "Single sign-on",
    security(()),
    responses((status = 302))
)]
pub async fn handle_start(
    State(state): State<IdentityState>,
    OriginalUri(uri): OriginalUri,
) -> Response {
    let query = uri.query().map_or_default(|q| format!("?{q}"));
    let target = format!("{}/sso/authorize{query}", state.config.sso_accounts_origin);
    redirect_302(&target, None)
}

#[utoipa::path(
    get,
    path = "/sso/authorize", operation_id = "authorize",
    tag = "Single sign-on",
    params(
        ("app" = String, Query, description = "Registered SSO app key"),
        ("redirect_uri" = String, Query, description = "Registered callback URL"),
        ("code_challenge" = String, Query, description = "PKCE S256 challenge"),
        ("state" = String, Query, description = "Client opaque state")
    ),
    security(()),
    responses((status = 302), (status = 400))
)]
pub async fn handle_authorize(
    State(state): State<IdentityState>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Query(query): Query<SsoAuthorizeQuery>,
) -> Response {
    let is_prod = state.config.is_production();
    let token = read_cookie(&headers, central_cookie_name(is_prod));
    let req_path = uri
        .path_and_query()
        .map_or("/sso/authorize", |pq| pq.as_str());
    match sso_authorize::execute(&state, &query, token.as_deref(), req_path).await {
        Ok(location) => redirect_302(&location, None),
        Err(err) => err.into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/sso/accounts", operation_id = "accounts",
    tag = "Single sign-on",
    params(("path" = Option<String>, Query, description = "Relative path on accounts host")),
    security(()),
    responses((status = 302))
)]
pub async fn handle_accounts(
    State(state): State<IdentityState>,
    Query(query): Query<SsoAccountsQuery>,
) -> Response {
    let rel = safe_relative_path(query.path.as_deref()).unwrap_or("/");
    let target = format!("{}{rel}", state.config.sso_accounts_origin);
    redirect_302(&target, None)
}

#[utoipa::path(
    get,
    path = "/sso/apps", operation_id = "apps",
    tag = "Single sign-on",
    responses((status = 200, body = ApiResponse<Vec<SsoAppResponseDto>>), (status = 401))
)]
pub async fn handle_apps(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<SsoAppResponseDto>>, AppError> {
    let uid = user.user_uuid()?;
    Ok(ApiResponse::ok(list_sso_apps::execute(&state, uid).await?))
}
