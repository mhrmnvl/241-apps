use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS,
    ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_EXPOSE_HEADERS, CONTENT_TYPE, ORIGIN, VARY,
};
use axum::http::{HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer, envelope_rejection,
};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::error::ExamError;
use crate::modules;
use crate::state::ExamState;

pub const PUBLIC_BODY_LIMIT_BYTES: usize = 64 * 1024;
pub const SYNC_BULK_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const UPLOAD_1MB_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const UPLOAD_2MB_BODY_LIMIT_BYTES: usize = 3 * 1024 * 1024;
pub const UPLOAD_10MB_BODY_LIMIT_BYTES: usize = 11 * 1024 * 1024;

const DEFAULT_TOO_LARGE_MSG: &str = "Ukuran permintaan melebihi batas maksimal";
const UPLOAD_1MB_TOO_LARGE_MSG: &str = "Ukuran berkas maksimal 1 MB";
const UPLOAD_2MB_TOO_LARGE_MSG: &str = "Ukuran gambar maksimal 2 MB";
const UPLOAD_10MB_TOO_LARGE_MSG: &str = "Ukuran berkas maksimal 10 MB";

const ALLOWED_CORS_METHODS: &str = "GET, POST, PUT, PATCH, DELETE, OPTIONS";
const ALLOWED_CORS_HEADERS: &str = concat!(
    "Content-Type, Authorization, X-Device-Id, X-Client-Platform, ",
    "X-SafeExamBrowser-ConfigKeyHash, X-SafeExamBrowser-RequestHash, X-Request-Id"
);
const EXPOSED_CORS_HEADERS: &str = "Content-Disposition, X-Request-Id";

#[derive(Clone)]
struct CorsOrigins {
    allowed: Arc<HashSet<String>>,
}

impl CorsOrigins {
    fn from_origins(origins: &[String]) -> Self {
        let mut set = HashSet::with_capacity(origins.len());
        for raw in origins {
            if let Ok(url) = reqwest::Url::parse(raw) {
                set.insert(url.origin().ascii_serialization());
            } else {
                set.insert(raw.trim().trim_end_matches('/').to_owned());
            }
        }
        Self {
            allowed: Arc::new(set),
        }
    }

    fn is_allowed(&self, origin: &str) -> bool {
        self.allowed.contains(origin)
    }
}

async fn map_payload_too_large_mw(
    State(too_large_msg): State<&'static str>,
    req: Request,
    next: Next,
) -> Response {
    let resp = next.run(req).await;
    if resp.status() != StatusCode::PAYLOAD_TOO_LARGE {
        return resp;
    }
    let is_json = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    if is_json {
        return resp;
    }
    ExamError::payload_too_large(too_large_msg).into_response()
}

fn with_limits<S>(
    router: Router<S>,
    body_limit: usize,
    timeout: Duration,
    too_large_msg: &'static str,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router
        .layer(DefaultBodyLimit::max(body_limit))
        .layer(body_limit_layer(body_limit))
        .layer(middleware::from_fn_with_state(
            too_large_msg,
            map_payload_too_large_mw,
        ))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            timeout,
        ))
}

fn build_api_routes(standard_timeout: Duration, bulk_timeout: Duration) -> Router<ExamState> {
    let tiers = [
        (
            modules::public_router(),
            PUBLIC_BODY_LIMIT_BYTES,
            standard_timeout,
            DEFAULT_TOO_LARGE_MSG,
        ),
        (
            modules::standard_router(),
            DEFAULT_BODY_LIMIT_BYTES,
            standard_timeout,
            DEFAULT_TOO_LARGE_MSG,
        ),
        (
            modules::sync_bulk_router(),
            SYNC_BULK_BODY_LIMIT_BYTES,
            bulk_timeout,
            DEFAULT_TOO_LARGE_MSG,
        ),
        (
            modules::upload_1mb_router(),
            UPLOAD_1MB_BODY_LIMIT_BYTES,
            bulk_timeout,
            UPLOAD_1MB_TOO_LARGE_MSG,
        ),
        (
            modules::upload_2mb_router(),
            UPLOAD_2MB_BODY_LIMIT_BYTES,
            bulk_timeout,
            UPLOAD_2MB_TOO_LARGE_MSG,
        ),
        (
            modules::upload_10mb_router(),
            UPLOAD_10MB_BODY_LIMIT_BYTES,
            bulk_timeout,
            UPLOAD_10MB_TOO_LARGE_MSG,
        ),
    ];
    tiers
        .into_iter()
        .fold(Router::new(), |acc, (sub, limit, timeout, msg)| {
            acc.merge(with_limits(sub, limit, timeout, msg))
        })
}

pub fn build_router(state: ExamState) -> Router {
    let standard_timeout = Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS);
    let bulk_timeout = state.bulk_request_timeout;
    let cors = CorsOrigins::from_origins(&state.allowed_origins);
    let health = with_limits(
        health_router(state.pool.clone()),
        PUBLIC_BODY_LIMIT_BYTES,
        standard_timeout,
        DEFAULT_TOO_LARGE_MSG,
    );
    let router = build_api_routes(standard_timeout, bulk_timeout)
        .with_state(state)
        .merge(health)
        .layer(middleware::from_fn_with_state(cors, cors_mw));
    apply_shared_layers(router)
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

async fn cors_mw(State(cors): State<CorsOrigins>, req: Request, next: Next) -> Response {
    let origin_header = req
        .headers()
        .get(ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(ToOwned::to_owned);
    let mut resp = if req.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(req).await
    };
    if let Some(origin) = origin_header {
        let headers = resp.headers_mut();
        headers.insert(VARY, HeaderValue::from_static("Origin"));
        if cors.is_allowed(&origin)
            && let Ok(val) = HeaderValue::from_str(&origin)
        {
            headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, val);
            for (name, value) in [
                (ACCESS_CONTROL_ALLOW_CREDENTIALS, "true"),
                (ACCESS_CONTROL_ALLOW_METHODS, ALLOWED_CORS_METHODS),
                (ACCESS_CONTROL_ALLOW_HEADERS, ALLOWED_CORS_HEADERS),
                (ACCESS_CONTROL_EXPOSE_HEADERS, EXPOSED_CORS_HEADERS),
            ] {
                headers.insert(name, HeaderValue::from_static(value));
            }
        }
    }
    resp
}
