use std::fmt::Write;

use axum::body::Body;
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

pub(crate) fn attachment_disposition(filename: &str) -> String {
    let safe = sanitize_disposition_filename(filename);
    let fallback: String = safe
        .chars()
        .map(|ch| {
            if ch.is_ascii() && (0x20..=0x7E).contains(&(ch as u32)) && !matches!(ch, '"' | '\\') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let encoded = percent_encode_rfc5987(&safe);
    format!("attachment; filename=\"{fallback}\"; filename*=UTF-8''{encoded}")
}

pub(crate) fn attachment_response(bytes: Vec<u8>, content_type: &str, filename: &str) -> Response {
    let ct = HeaderValue::from_str(content_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let cl = HeaderValue::from_str(&bytes.len().to_string())
        .unwrap_or_else(|_| HeaderValue::from_static("0"));
    let disp = HeaderValue::from_str(&attachment_disposition(filename))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment; filename=\"download\""));
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, ct),
            (CONTENT_LENGTH, cl),
            (CONTENT_DISPOSITION, disp),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        Body::from(bytes),
    )
        .into_response()
}

fn sanitize_disposition_filename(raw: &str) -> String {
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let mut cleaned: String = leaf
        .chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '"' | '\\' | '/'))
        .collect();
    while cleaned.contains("..") {
        cleaned = cleaned.replace("..", ".");
    }
    let trimmed = cleaned.trim().trim_start_matches('.').trim();
    if trimmed.is_empty() {
        "download".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn percent_encode_rfc5987(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let safe = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'!' | b'#' | b'$' | b'&' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~'
            );
        if safe {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use axum::http::header::{
        CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
    };

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn sets_attachment_security_headers() -> TestResult {
        let resp = attachment_response(b"hello".to_vec(), "application/pdf", "../bukti bayar.pdf");
        assert_eq!(resp.status(), StatusCode::OK);
        let headers = resp.headers();
        assert_eq!(
            headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()),
            Some("application/pdf")
        );
        assert_eq!(
            headers.get(CONTENT_LENGTH).and_then(|v| v.to_str().ok()),
            Some("5")
        );
        assert_eq!(
            headers
                .get(X_CONTENT_TYPE_OPTIONS)
                .and_then(|v| v.to_str().ok()),
            Some("nosniff")
        );
        assert_eq!(
            headers.get(CACHE_CONTROL).and_then(|v| v.to_str().ok()),
            Some("no-store")
        );
        let disp = headers
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .ok_or("missing content-disposition")?;
        assert!(disp.starts_with("attachment; filename=\""));
        assert!(!disp.contains(".."));
        assert!(!disp.contains('/'));
        Ok(())
    }
}
