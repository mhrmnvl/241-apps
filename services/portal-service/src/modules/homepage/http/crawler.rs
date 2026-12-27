use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use service_kit::error::AppError;

use super::super::domain::{default_site_meta, normalize_meta_path};
use super::super::html_builder::{build_preview_page, build_robots_txt, build_sitemap_xml};
use super::super::use_cases::{meta, sitemap};
use super::percent_path::decode_percent_lossy;
use crate::state::PortalState;

const API_PREFIXES: [&str; 6] = ["/portal", "/api", "/auth", "/files", "/docs", "/health"];

fn is_api_path(path: &str) -> bool {
    API_PREFIXES.iter().any(|prefix| {
        path == *prefix
            || (path.starts_with(prefix) && path.as_bytes().get(prefix.len()) == Some(&b'/'))
    })
}

async fn preview_page(state: &PortalState, raw_path: &str) -> Response {
    let normalized = normalize_meta_path(Some(raw_path));
    let meta = match meta::get_public_meta(state, Some(&normalized)).await {
        Ok(dto) => dto,
        Err(AppError::NotFound { .. }) => default_site_meta(&state.portal_base_url, &normalized),
        Err(err) => {
            tracing::warn!(
                error = %err,
                path = %normalized,
                "failed to load the page metadata; using the default metadata"
            );
            default_site_meta(&state.portal_base_url, &normalized)
        }
    };
    Html(build_preview_page(&meta)).into_response()
}

pub(crate) async fn handle_sitemap_xml(
    State(state): State<PortalState>,
) -> Result<Response, AppError> {
    let entries = sitemap::get_sitemap(&state).await?;
    let xml = build_sitemap_xml(&state.portal_base_url, &entries);
    Ok((
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("application/xml; charset=utf-8"),
        )],
        xml,
    )
        .into_response())
}

pub(crate) async fn handle_robots_txt(State(state): State<PortalState>) -> Response {
    let body = build_robots_txt(&state.portal_base_url);
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )],
        body,
    )
        .into_response()
}

pub(crate) async fn handle_front_page_preview(State(state): State<PortalState>) -> Response {
    preview_page(&state, "/").await
}

pub(crate) async fn handle_page_preview(
    method: Method,
    uri: Uri,
    State(state): State<PortalState>,
) -> Response {
    if is_api_path(&decode_percent_lossy(uri.path())) {
        return AppError::not_found("ENDPOINT_NOT_FOUND").into_response();
    }
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    preview_page(&state, uri.path()).await
}
