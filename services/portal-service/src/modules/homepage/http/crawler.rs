use axum::Extension;
use axum::extract::State;
use axum::http::header::{CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;

use super::super::domain::{default_site_meta, normalize_meta_path};
use super::super::html_builder::{build_robots_txt, build_sitemap_xml, inject_meta_html};
use super::super::use_cases::{meta, sitemap};
use super::static_assets::{
    HtmlCache, StaticLookup, decode_percent_lossy, has_unsafe_path_tokens, load_index_html,
    resolve_static_asset_sync,
};
use crate::state::PortalState;

const API_PREFIXES: [&str; 6] = ["/portal", "/api", "/auth", "/files", "/docs", "/health"];

fn is_api_path(path: &str) -> bool {
    API_PREFIXES.iter().any(|prefix| {
        path == *prefix
            || (path.starts_with(prefix) && path.as_bytes().get(prefix.len()) == Some(&b'/'))
    })
}

async fn serve_spa_html(state: &PortalState, cache: &HtmlCache, raw_path: &str) -> Response {
    let Some(template) = load_index_html(state, cache).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let normalized = normalize_meta_path(Some(raw_path));
    let meta = match meta::get_public_meta(state, Some(&normalized)).await {
        Ok(dto) => dto,
        Err(AppError::NotFound { .. }) => default_site_meta(&state.portal_base_url, &normalized),
        Err(err) => {
            tracing::warn!(
                error = %err,
                path = %normalized,
                "gagal memuat metadata SPA; menggunakan metadata bawaan"
            );
            default_site_meta(&state.portal_base_url, &normalized)
        }
    };
    let html = inject_meta_html(&template, &meta);
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=utf-8"),
        )],
        html,
    )
        .into_response()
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

pub(crate) async fn handle_spa_root(
    State(state): State<PortalState>,
    Extension(html_cache): Extension<HtmlCache>,
) -> Response {
    serve_spa_html(&state, &html_cache, "/").await
}

pub(crate) async fn handle_spa_fallback(
    method: Method,
    uri: Uri,
    State(state): State<PortalState>,
    Extension(html_cache): Extension<HtmlCache>,
) -> Response {
    let path = uri.path().to_owned();
    let decoded_path = decode_percent_lossy(&path);
    if is_api_path(&decoded_path) {
        return AppError::not_found("Endpoint tidak ditemukan").into_response();
    }
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    if has_unsafe_path_tokens(&path) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let rel_path = decoded_path.trim_start_matches('/').to_owned();
    let dist_path = state.portal_dist_path.clone();
    let lookup =
        tokio::task::spawn_blocking(move || resolve_static_asset_sync(&dist_path, &rel_path))
            .await
            .unwrap_or(StaticLookup::NotFound);
    match lookup {
        StaticLookup::Asset {
            bytes,
            content_type,
        } => (
            StatusCode::OK,
            [
                (CONTENT_TYPE, HeaderValue::from_static(content_type)),
                (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            ],
            bytes,
        )
            .into_response(),
        StaticLookup::Forbidden => StatusCode::NOT_FOUND.into_response(),
        StaticLookup::NotFound => serve_spa_html(&state, &html_cache, &path).await,
    }
}
