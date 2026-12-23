use std::collections::HashSet;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS,
    ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_EXPOSE_HEADERS, ORIGIN, VARY,
};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

const ALLOWED_CORS_METHODS: &str = "GET, POST, PUT, PATCH, DELETE, OPTIONS";
const ALLOWED_CORS_HEADERS: &str = concat!(
    "Content-Type, Authorization, X-Device-Id, X-Client-Platform, ",
    "X-SafeExamBrowser-ConfigKeyHash, X-SafeExamBrowser-RequestHash, X-Request-Id"
);
const EXPOSED_CORS_HEADERS: &str = "Content-Disposition, X-Request-Id";

#[derive(Clone)]
pub(crate) struct CorsOrigins {
    allowed: Arc<HashSet<String>>,
}

impl CorsOrigins {
    pub(crate) fn from_origins(origins: &[String]) -> Self {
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

pub(crate) async fn cors_mw(State(cors): State<CorsOrigins>, req: Request, next: Next) -> Response {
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
