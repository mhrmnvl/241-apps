use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS,
    ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_EXPOSE_HEADERS, ORIGIN, VARY,
};
use axum::http::{HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use platform_core::health::health_router;
use platform_core::middleware::{
    DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT_SECS, body_limit_layer,
};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::modules;
use crate::state::ExamState;

pub const PUBLIC_BODY_LIMIT_BYTES: usize = 64 * 1024;
pub const SYNC_BULK_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const UPLOAD_1MB_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const UPLOAD_2MB_BODY_LIMIT_BYTES: usize = 3 * 1024 * 1024;
pub const UPLOAD_10MB_BODY_LIMIT_BYTES: usize = 11 * 1024 * 1024;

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

fn with_limits(
    router: Router<ExamState>,
    body_limit: usize,
    timeout: Duration,
) -> Router<ExamState> {
    router
        .layer(DefaultBodyLimit::max(body_limit))
        .layer(body_limit_layer(body_limit))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            timeout,
        ))
}

pub fn build_router(state: ExamState) -> Router {
    let standard_timeout = Duration::from_secs(DEFAULT_REQUEST_TIMEOUT_SECS);
    let bulk_timeout = state.bulk_request_timeout;
    let cors = CorsOrigins::from_origins(&state.allowed_origins);

    let health_routes = health_router(state.pool.clone())
        .layer(DefaultBodyLimit::max(PUBLIC_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(PUBLIC_BODY_LIMIT_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            standard_timeout,
        ));

    let public_seb_routes = with_limits(
        modules::public_router(),
        PUBLIC_BODY_LIMIT_BYTES,
        standard_timeout,
    );
    let standard_routes = with_limits(
        modules::standard_router(),
        DEFAULT_BODY_LIMIT_BYTES,
        standard_timeout,
    );
    let sync_bulk_routes = with_limits(
        modules::sync_bulk_router(),
        SYNC_BULK_BODY_LIMIT_BYTES,
        bulk_timeout,
    );
    let small_upload_routes = with_limits(
        modules::upload_1mb_router(),
        UPLOAD_1MB_BODY_LIMIT_BYTES,
        bulk_timeout,
    );
    let image_upload_routes = with_limits(
        modules::upload_2mb_router(),
        UPLOAD_2MB_BODY_LIMIT_BYTES,
        bulk_timeout,
    );
    let large_upload_routes = with_limits(
        modules::upload_10mb_router(),
        UPLOAD_10MB_BODY_LIMIT_BYTES,
        bulk_timeout,
    );

    let router = public_seb_routes
        .merge(standard_routes)
        .merge(sync_bulk_routes)
        .merge(small_upload_routes)
        .merge(image_upload_routes)
        .merge(large_upload_routes)
        .with_state(state)
        .merge(health_routes)
        .layer(middleware::from_fn_with_state(cors, cors_mw));

    apply_shared_layers(router)
}

fn apply_shared_layers(router: Router) -> Router {
    let x_request_id = HeaderName::from_static("x-request-id");
    router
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
    let is_preflight = req.method() == Method::OPTIONS;
    let mut resp = if is_preflight {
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
            headers.insert(
                ACCESS_CONTROL_ALLOW_CREDENTIALS,
                HeaderValue::from_static("true"),
            );
            headers.insert(
                ACCESS_CONTROL_ALLOW_METHODS,
                HeaderValue::from_static(ALLOWED_CORS_METHODS),
            );
            headers.insert(
                ACCESS_CONTROL_ALLOW_HEADERS,
                HeaderValue::from_static(ALLOWED_CORS_HEADERS),
            );
            headers.insert(
                ACCESS_CONTROL_EXPOSE_HEADERS,
                HeaderValue::from_static(EXPOSED_CORS_HEADERS),
            );
        }
    }
    resp
}
