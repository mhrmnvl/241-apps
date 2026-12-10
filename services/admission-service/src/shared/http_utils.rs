use std::fmt::Write as _;

use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use chrono::{DateTime, NaiveDate, NaiveDateTime};
use platform_core::error::AppError;
use serde::Deserialize;
use serde::de::Deserializer;
use uuid::Uuid;

const INVALID_DATE_MESSAGE: &str = "Format tanggal tidak valid";

pub fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(AUTHORIZATION)?.to_str().ok()?.trim();
    let (scheme, token) = raw.split_once(char::is_whitespace)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let trimmed = token.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

pub fn content_disposition(disposition_type: &str, filename: &str) -> String {
    let kind = if disposition_type.eq_ignore_ascii_case("attachment") {
        "attachment"
    } else {
        "inline"
    };
    let sanitized = filename.replace(['/', '\\'], "_");
    let fallback: String = sanitized
        .chars()
        .map(|ch| {
            if ch.is_ascii()
                && (0x20..=0x7E).contains(&(ch as u32))
                && !matches!(ch, '"' | '\\' | '/')
            {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let encoded = percent_encode_rfc5987(&sanitized);
    format!("{kind}; filename=\"{fallback}\"; filename*=UTF-8''{encoded}")
}

fn percent_encode_rfc5987(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let unreserved =
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'!');
        if unreserved {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

pub fn escape_like(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

pub fn parse_flexible_date(raw: &str) -> Result<NaiveDate, AppError> {
    let trimmed = raw.trim();
    if trimmed.len() == 10 {
        let bytes = trimmed.as_bytes();
        if matches!((bytes.get(4), bytes.get(7)), (Some(b'-'), Some(b'-'))) {
            return NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
                .map_err(|_| AppError::bad_request(INVALID_DATE_MESSAGE));
        }
        return Err(AppError::bad_request(INVALID_DATE_MESSAGE));
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.date_naive());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S%.f") {
        return Ok(ndt.date());
    }
    Err(AppError::bad_request(INVALID_DATE_MESSAGE))
}

pub fn parse_optional_uuid(raw: Option<&str>, field_label: &str) -> Result<Option<Uuid>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request(format!("{field_label} tidak valid")))
}

pub fn format_rupiah_id(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let len = digits.len();
    let mut grouped = String::with_capacity(len + len / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    if amount < 0 {
        format!("-Rp {grouped}")
    } else {
        format!("Rp {grouped}")
    }
}

pub fn require_trimmed_non_empty(
    raw: &str,
    max_chars: usize,
    empty_msg: &str,
    too_long_msg: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(empty_msg));
    }
    if trimmed.chars().count() > max_chars {
        return Err(AppError::bad_request(too_long_msg));
    }
    Ok(trimmed.to_owned())
}

pub fn deserialize_optional_bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    struct OptBoolVisitor;

    impl<'de> serde::de::Visitor<'de> for OptBoolVisitor {
        type Value = Option<bool>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an optional boolean or boolean string")
        }

        fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_some<D2: Deserializer<'de>>(
            self,
            deserializer: D2,
        ) -> Result<Self::Value, D2::Error> {
            deserializer.deserialize_any(self)
        }

        fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Self::Value, E> {
            Ok(Some(v))
        }

        fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
            match v.trim().to_ascii_lowercase().as_str() {
                "" => Ok(None),
                "true" | "1" => Ok(Some(true)),
                "false" | "0" => Ok(Some(false)),
                _ => Err(E::custom("nilai boolean tidak valid")),
            }
        }
    }

    deserializer.deserialize_option(OptBoolVisitor)
}

pub fn deserialize_optional_uuid<'de, D>(deserializer: D) -> Result<Option<Uuid>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    let Some(trimmed) = raw.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| serde::de::Error::custom("format UUID tidak valid"))
}

pub fn deserialize_optional_from_str<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    let Some(trimmed) = raw.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    trimmed
        .parse::<T>()
        .map(Some)
        .map_err(serde::de::Error::custom)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;
    use axum::http::header::AUTHORIZATION;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn extracts_bearer_token_case_insensitively() {
        let mut headers = HeaderMap::new();
        assert_eq!(extract_bearer_token(&headers), None);

        headers.insert(AUTHORIZATION, HeaderValue::from_static("Basic abc"));
        assert_eq!(extract_bearer_token(&headers), None);

        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_static("Bearer   tok-123  "),
        );
        assert_eq!(extract_bearer_token(&headers), Some("tok-123".to_owned()));

        headers.insert(AUTHORIZATION, HeaderValue::from_static("bearer tok-456"));
        assert_eq!(extract_bearer_token(&headers), Some("tok-456".to_owned()));
    }

    #[test]
    fn builds_rfc5987_content_disposition_safely() {
        assert_eq!(
            content_disposition("inline", "kk.pdf"),
            "inline; filename=\"kk.pdf\"; filename*=UTF-8''kk.pdf"
        );
        let quoted = content_disposition("attachment", "Brosur \"PPDB\".pdf");
        assert_eq!(
            quoted,
            "attachment; filename=\"Brosur _PPDB_.pdf\"; filename*=UTF-8''Brosur%20%22PPDB%22.pdf"
        );
        let injected = content_disposition("inline", "a\"b\r\nSet-Cookie: x=1.pdf");
        assert!(!injected.contains('\r'));
        assert!(!injected.contains('\n'));
        assert_eq!(injected.matches('"').count(), 2);
        assert!(injected.contains("%0D%0A"));

        let traversal = content_disposition("attachment", "../../etc/passwd.pdf");
        assert!(!traversal.contains('/'));
        assert!(!traversal.contains('\\'));
        assert!(!traversal.contains("%2F"));
        assert!(!traversal.contains("%5C"));

        let mixed = content_disposition("inline", "a/b\\c.pdf");
        assert!(!mixed.contains('/'));
        assert!(!mixed.contains('\\'));
        assert_eq!(
            mixed,
            "inline; filename=\"a_b_c.pdf\"; filename*=UTF-8''a_b_c.pdf"
        );
    }

    #[test]
    fn escapes_sql_like_wildcards_and_formats_rupiah() {
        assert_eq!(escape_like("100%_a\\b"), "100\\%\\_a\\\\b");
        assert_eq!(format_rupiah_id(0), "Rp 0");
        assert_eq!(format_rupiah_id(200_000), "Rp 200.000");
        assert_eq!(format_rupiah_id(1_250_000), "Rp 1.250.000");
        assert_eq!(format_rupiah_id(-50_000), "-Rp 50.000");
    }

    #[test]
    fn parses_flexible_dates_and_optional_uuids() -> TestResult {
        let expected = NaiveDate::from_ymd_opt(2026, 7, 1).ok_or("invalid date")?;
        assert_eq!(parse_flexible_date("2026-07-01")?, expected);
        assert_eq!(parse_flexible_date("2026-07-01T10:15:00Z")?, expected);
        assert!(parse_flexible_date("2026-02-30").is_err());

        assert_eq!(parse_optional_uuid(None, "waveId")?, None);
        assert_eq!(parse_optional_uuid(Some("   "), "waveId")?, None);
        let id = Uuid::new_v4();
        assert_eq!(
            parse_optional_uuid(Some(&id.to_string()), "waveId")?,
            Some(id)
        );
        assert!(parse_optional_uuid(Some("not-a-uuid"), "waveId").is_err());
        Ok(())
    }
}
