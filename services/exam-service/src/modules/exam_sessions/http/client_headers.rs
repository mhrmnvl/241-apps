use axum::http::HeaderMap;
use service_kit::error::AppError;

use crate::modules::exam_sessions::domain::client_gate::ClientPlatform;

const WEB_CLIENT_HEADER: &str = "x-client-platform";
const WEB_CLIENT_VALUE: &str = "web";
const DEVICE_ID_HEADER: &str = "x-device-id";
const MAX_DEVICE_ID_LEN: usize = 100;

pub(super) fn platform_from_headers(headers: &HeaderMap) -> ClientPlatform {
    let is_web_hdr = headers
        .get(WEB_CLIENT_HEADER)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v == WEB_CLIENT_VALUE);
    if is_web_hdr || headers.contains_key("origin") || headers.contains_key("sec-fetch-site") {
        ClientPlatform::Web
    } else {
        ClientPlatform::Native
    }
}

pub(super) fn parse_device_id_header(headers: &HeaderMap) -> Result<String, AppError> {
    let value = headers
        .get(DEVICE_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::bad_request("DEVICE_ID_REQUIRED"))?;
    if value.trim().is_empty() || value.len() > MAX_DEVICE_ID_LEN {
        return Err(AppError::bad_request("DEVICE_ID_REQUIRED"));
    }
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderValue, StatusCode};

    use super::*;

    #[test]
    fn detects_web_and_native_platforms_from_headers() {
        let empty = HeaderMap::new();
        assert_eq!(platform_from_headers(&empty), ClientPlatform::Native);

        let mut web = HeaderMap::new();
        web.insert(WEB_CLIENT_HEADER, HeaderValue::from_static("web"));
        assert_eq!(platform_from_headers(&web), ClientPlatform::Web);

        let mut origin = HeaderMap::new();
        origin.insert("origin", HeaderValue::from_static("https://exam.example"));
        assert_eq!(platform_from_headers(&origin), ClientPlatform::Web);

        let mut sec_fetch = HeaderMap::new();
        sec_fetch.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
        assert_eq!(platform_from_headers(&sec_fetch), ClientPlatform::Web);

        let mut native_hdr = HeaderMap::new();
        native_hdr.insert(WEB_CLIENT_HEADER, HeaderValue::from_static("native"));
        assert_eq!(platform_from_headers(&native_hdr), ClientPlatform::Native);
    }

    #[test]
    fn parses_device_id_header_and_rejects_missing_blank_or_too_long() {
        let empty = HeaderMap::new();
        assert_eq!(
            parse_device_id_header(&empty)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut blank = HeaderMap::new();
        blank.insert(DEVICE_ID_HEADER, HeaderValue::from_static("   "));
        assert_eq!(
            parse_device_id_header(&blank)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut ok = HeaderMap::new();
        ok.insert(DEVICE_ID_HEADER, HeaderValue::from_static("tablet-01"));
        assert_eq!(
            parse_device_id_header(&ok).ok().as_deref(),
            Some("tablet-01")
        );

        let too_long = "x".repeat(101);
        let mut long_hdr = HeaderMap::new();
        if let Ok(val) = HeaderValue::from_str(&too_long) {
            long_hdr.insert(DEVICE_ID_HEADER, val);
        }
        assert_eq!(
            parse_device_id_header(&long_hdr)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
    }
}
