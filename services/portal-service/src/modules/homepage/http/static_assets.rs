use std::path::Path;
use std::sync::Arc;

use tokio::sync::OnceCell;

use crate::state::PortalState;

#[derive(Clone, Default)]
pub(crate) struct HtmlCache(Arc<OnceCell<String>>);

pub(crate) enum StaticLookup {
    Asset {
        bytes: Vec<u8>,
        content_type: &'static str,
    },
    Forbidden,
    NotFound,
}

pub(crate) fn decode_percent_lossy(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut idx = 0;
    while idx < bytes.len() {
        if bytes[idx] == b'%'
            && idx + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[idx + 1..idx + 3])
            && let Ok(val) = u8::from_str_radix(hex, 16)
        {
            out.push(val);
            idx += 3;
            continue;
        }
        out.push(bytes[idx]);
        idx += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(crate) fn has_unsafe_path_tokens(raw_path: &str) -> bool {
    let decoded = decode_percent_lossy(raw_path);
    [raw_path, decoded.as_str()]
        .iter()
        .any(|s| s.contains("..") || s.contains('\\') || s.contains('\0'))
}

fn mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("js" | "mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("gif") => "image/gif",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml; charset=utf-8",
        Some("webmanifest") => "application/manifest+json; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub(crate) fn resolve_static_asset_sync(dist_path: &str, rel_path: &str) -> StaticLookup {
    if rel_path.is_empty() || rel_path == "index.html" {
        return StaticLookup::NotFound;
    }
    let Ok(canonical_root) = std::fs::canonicalize(dist_path) else {
        return StaticLookup::NotFound;
    };
    let Ok(canonical_candidate) = std::fs::canonicalize(canonical_root.join(rel_path)) else {
        return StaticLookup::NotFound;
    };
    if !canonical_candidate.starts_with(&canonical_root) {
        return StaticLookup::Forbidden;
    }
    if canonical_candidate == canonical_root.join("index.html") {
        return StaticLookup::NotFound;
    }
    let Ok(metadata) = std::fs::metadata(&canonical_candidate) else {
        return StaticLookup::NotFound;
    };
    if !metadata.is_file() {
        return StaticLookup::NotFound;
    }
    match std::fs::read(&canonical_candidate) {
        Ok(bytes) => StaticLookup::Asset {
            bytes,
            content_type: mime_for_path(&canonical_candidate),
        },
        Err(_) => StaticLookup::NotFound,
    }
}

fn read_index_html_sync(dist_path: &str) -> Result<String, ()> {
    let canonical_root = std::fs::canonicalize(dist_path).map_err(|_| ())?;
    let canonical_index =
        std::fs::canonicalize(canonical_root.join("index.html")).map_err(|_| ())?;
    if !canonical_index.starts_with(&canonical_root) {
        return Err(());
    }
    std::fs::read_to_string(canonical_index).map_err(|_| ())
}

pub(crate) async fn load_index_html(state: &PortalState, cache: &HtmlCache) -> Option<String> {
    let dist_path = state.portal_dist_path.clone();
    if state.cache_html {
        cache
            .0
            .get_or_try_init(|| async move {
                tokio::task::spawn_blocking(move || read_index_html_sync(&dist_path))
                    .await
                    .map_err(|_| ())?
            })
            .await
            .ok()
            .cloned()
    } else {
        tokio::task::spawn_blocking(move || read_index_html_sync(&dist_path))
            .await
            .ok()
            .and_then(Result::ok)
    }
}
