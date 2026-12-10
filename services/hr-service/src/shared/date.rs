use chrono::{DateTime, NaiveDate, NaiveDateTime};
use platform_core::error::AppError;

fn is_iso_date(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(idx, byte)| idx == 4 || idx == 7 || byte.is_ascii_digit())
}

pub fn parse_flexible_date(raw: &str) -> Result<NaiveDate, AppError> {
    let trimmed = raw.trim();
    if is_iso_date(trimmed)
        && let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
    {
        return Ok(date);
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.date_naive());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S%.f") {
        return Ok(ndt.date());
    }
    Err(AppError::bad_request_code(
        "INVALID_DATE",
        format!("Invalid date '{raw}': expected YYYY-MM-DD or RFC 3339 timestamp"),
    ))
}
