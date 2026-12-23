use platform_core::error::AppError;
use axum::http::HeaderMap;
use jiff::{SignedDuration, Timestamp};


pub const WEB_CLIENT_HEADER: &str = "x-client-platform";
pub const WEB_CLIENT_VALUE: &str = "web";
pub const DEVICE_ID_HEADER: &str = "x-device-id";
pub const MAX_DEVICE_ID_LEN: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientPlatform {
    Web,
    Native,
}

#[derive(Debug, Clone, Copy)]
pub struct LateGateInput {
    pub now: Timestamp,
    pub schedule_starts_at: Timestamp,
    pub late_tolerance_minutes: i32,
    pub allow_late_entry: bool,
    pub started_at: Option<Timestamp>,
}

pub fn platform_from_headers(headers: &HeaderMap) -> ClientPlatform {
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

pub fn parse_device_id_header(headers: &HeaderMap) -> Result<String, AppError> {
    let value = headers
        .get(DEVICE_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::bad_request("DEVICE_ID_REQUIRED"))?;
    if value.trim().is_empty() || value.len() > MAX_DEVICE_ID_LEN {
        return Err(AppError::bad_request("DEVICE_ID_REQUIRED"));
    }
    Ok(value.to_owned())
}

pub fn assert_client_verified(
    platform: ClientPlatform,
    seb_verified: bool,
    allow_web: bool,
) -> Result<(), AppError> {
    if platform == ClientPlatform::Web && !allow_web {
        return Err(AppError::forbidden("WEB_NOT_ALLOWED"));
    }
    if platform == ClientPlatform::Web && !seb_verified {
        return Err(AppError::forbidden("SEB_REQUIRED"));
    }
    Ok(())
}

pub fn assert_not_late(input: LateGateInput) -> Result<(), AppError> {
    let late_from = input.schedule_starts_at
        + SignedDuration::from_mins(i64::from(input.late_tolerance_minutes));
    let reference = input.started_at.unwrap_or(input.now);
    if reference > late_from && !input.allow_late_entry {
        return Err(AppError::forbidden("LATE_ENTRY_FORBIDDEN"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderValue, StatusCode};

    use super::*;

    fn ts(h: i8, m: i8, s: i8) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(jiff::civil::date(2026, 11, 2).at(h, m, s, 0))
            .unwrap_or(Timestamp::UNIX_EPOCH)
    }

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
    fn enforces_web_not_allowed_and_seb_required() {
        assert!(assert_client_verified(ClientPlatform::Native, false, false).is_ok());
        assert!(assert_client_verified(ClientPlatform::Web, true, true).is_ok());

        let web_denied = assert_client_verified(ClientPlatform::Web, true, false).err();
        assert!(matches!(
            web_denied,
            Some(AppError::ForbiddenCode {
                code: "WEB_NOT_ALLOWED",
                ..
            })
        ));

        let seb_missing = assert_client_verified(ClientPlatform::Web, false, true).err();
        assert!(matches!(
            seb_missing,
            Some(AppError::ForbiddenCode {
                code: "SEB_REQUIRED",
                ..
            })
        ));
    }

    #[test]
    fn enforces_late_entry_tolerance_and_overrides() {
        let starts = ts(1, 0, 0);
        assert!(
            assert_not_late(LateGateInput {
                now: ts(1, 15, 0),
                schedule_starts_at: starts,
                late_tolerance_minutes: 15,
                allow_late_entry: false,
                started_at: None,
            })
            .is_ok()
        );

        let err = assert_not_late(LateGateInput {
            now: ts(1, 15, 1),
            schedule_starts_at: starts,
            late_tolerance_minutes: 15,
            allow_late_entry: false,
            started_at: None,
        })
        .err();
        assert!(matches!(
            err,
            Some(AppError::ForbiddenCode {
                code: "LATE_ENTRY_FORBIDDEN",
                ..
            })
        ));

        assert!(
            assert_not_late(LateGateInput {
                now: ts(1, 45, 0),
                schedule_starts_at: starts,
                late_tolerance_minutes: 15,
                allow_late_entry: true,
                started_at: None,
            })
            .is_ok()
        );

        assert!(
            assert_not_late(LateGateInput {
                now: ts(1, 45, 0),
                schedule_starts_at: starts,
                late_tolerance_minutes: 15,
                allow_late_entry: false,
                started_at: Some(ts(1, 5, 0)),
            })
            .is_ok()
        );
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
