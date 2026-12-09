use chrono::{DateTime, NaiveDate, NaiveDateTime};
use platform_core::error::AppError;

const INVALID_DATE_MESSAGE: &str = "Format tanggal tidak valid";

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
