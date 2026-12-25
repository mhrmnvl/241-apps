use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{ConnectInfo, MatchedPath, Request, State};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS,
    ACCESS_CONTROL_ALLOW_ORIGIN, ORIGIN, VARY,
};
use axum::http::{HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use platform_core::change_log::with_change_log;
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer, envelope_rejection,
};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::modules::audit_logs::use_cases::ingest::LocalAuditLog;
use crate::modules::{
    accounts, audit_logs, auth, permissions, profiles, reference_data, roles, school_units,
    sessions, sso, users,
};
use crate::state::IdentityState;

const BULK_REQUEST_TIMEOUT_SECS: u64 = 120;

#[derive(Clone)]
struct CorsOrigins {
    allow_any: bool,
    allowed: Arc<HashSet<String>>,
}

impl CorsOrigins {
    fn from_state(state: &IdentityState) -> Self {
        let mut set = HashSet::new();
        let mut allow_any = false;
        for raw in &state.config.frontend_urls {
            if raw == "*" && !state.config.is_production() {
                allow_any = true;
            } else if let Ok(url) = reqwest::Url::parse(raw) {
                set.insert(url.origin().ascii_serialization());
            }
        }
        if !state.config.is_production() {
            if let Ok(url) = reqwest::Url::parse(&state.config.sso_accounts_origin) {
                set.insert(url.origin().ascii_serialization());
            }
            for origin in state.config.sso_app_origins() {
                set.insert(origin);
            }
        }
        Self {
            allow_any,
            allowed: Arc::new(set),
        }
    }

    fn is_allowed(&self, origin: &str) -> bool {
        self.allow_any || self.allowed.contains(origin)
    }
}

pub fn build_router(state: IdentityState) -> Router {
    let audit_log = Arc::new(LocalAuditLog::new(state.pool.clone()));
    let standard_timeout = Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS);
    let bulk_timeout = Duration::from_secs(BULK_REQUEST_TIMEOUT_SECS);
    let health = health_router(state.pool.clone()).layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        standard_timeout,
    ));
    let cors = CorsOrigins::from_state(&state);

    let json_routes = Router::new()
        .merge(auth::router())
        .merge(sso::router())
        .merge(audit_logs::router())
        .merge(reference_data::router())
        .merge(school_units::router())
        .merge(accounts::router())
        .merge(users::router())
        .merge(roles::router())
        .merge(permissions::router())
        .merge(sessions::router())
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            standard_timeout,
        ));

    let profile_routes = profiles::router().layer(TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        standard_timeout,
    ));

    let bulk_routes = accounts::bulk_router()
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            bulk_timeout,
        ));

    let api = json_routes
        .merge(profile_routes)
        .merge(bulk_routes)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            default_rate_limit_mw,
        ))
        .with_state(state)
        .merge(health);

    apply_shared_layers(
        with_change_log(api, audit_log).layer(middleware::from_fn_with_state(cors, cors_mw)),
    )
}

fn apply_shared_layers(router: Router) -> Router {
    let x_request_id = HeaderName::from_static("x-request-id");
    router
        .layer(axum::middleware::map_response(envelope_rejection))
        .layer(TraceLayer::new_for_http())
        .layer(PropagateRequestIdLayer::new(x_request_id.clone()))
        .layer(SetRequestIdLayer::new(x_request_id, MakeRequestUuid))
        .layer(CatchPanicLayer::new())
}

fn should_skip_default_rate_limit(method: &Method, path: &str) -> bool {
    path == "/health"
        || path == "/auth/introspect"
        || (method == Method::POST && path == "/audit-logs")
        || path == "/profiles/batch"
        || path == "/profiles/names"
        || path.starts_with("/profiles/by-role/")
        || path == "/addresses"
        || path == "/addresses/by-user-ids"
        || path == "/religions/active"
        || path == "/religions/by-ids"
        || path == "/blood-types/by-ids"
        || path == "/regions/by-codes"
        || path == "/school-units/profile"
        || path == "/accounts"
        || path.starts_with("/accounts/")
}

async fn default_rate_limit_mw(
    State(state): State<IdentityState>,
    req: Request,
    next: Next,
) -> Response {
    if should_skip_default_rate_limit(req.method(), req.uri().path()) {
        return next.run(req).await;
    }
    let peer_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip());
    let path = req
        .extensions()
        .get::<MatchedPath>()
        .map_or(req.uri().path(), MatchedPath::as_str);
    let endpoint = format!("{} {path}", req.method());
    if let Err(resp) = state
        .rate_limiter
        .check_default(req.headers(), peer_ip, &endpoint)
    {
        return resp;
    }
    next.run(req).await
}

async fn cors_mw(State(cors): State<CorsOrigins>, req: Request, next: Next) -> Response {
    let origin_header = req
        .headers()
        .get(ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned);
    let is_preflight = req.method() == Method::OPTIONS;
    let mut resp = if is_preflight {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };
    if let Some(origin) = origin_header
        && cors.is_allowed(&origin)
        && let Ok(val) = HeaderValue::from_str(&origin)
    {
        let headers = resp.headers_mut();
        headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, val);
        headers.insert(VARY, HeaderValue::from_static("Origin"));
        headers.insert(
            ACCESS_CONTROL_ALLOW_CREDENTIALS,
            HeaderValue::from_static("true"),
        );
        headers.insert(
            ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST, PUT, PATCH, DELETE, OPTIONS"),
        );
        headers.insert(
            ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("Content-Type, Authorization"),
        );
    }
    resp
}
