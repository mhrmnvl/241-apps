use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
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

pub fn parse_flexible_date(raw: &str) -> Result<Date, AppError> {
    let trimmed = raw.trim();
    if is_iso_date(trimmed)
        && let Ok(date) = trimmed.parse::<Date>()
    {
        return Ok(date);
    }
    if let Ok(ndt) = trimmed.parse::<DateTime>() {
        return Ok(ndt.date());
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Ok(ts.to_zoned_datetime(TimeZone::UTC).date());
    }
    Err(AppError::bad_request_code(
        "INVALID_DATE",
        format!("Invalid date '{raw}': expected YYYY-MM-DD or RFC 3339 timestamp"),
    ))
}
