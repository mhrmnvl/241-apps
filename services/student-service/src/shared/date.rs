use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use platform_core::error::AppError;

const INVALID_DATE_MESSAGE: &str = "Format tanggal tidak valid";

pub fn parse_flexible_date(raw: &str) -> Result<Date, AppError> {
    let trimmed = raw.trim();
    if trimmed.len() == 10 {
        let bytes = trimmed.as_bytes();
        if matches!((bytes.get(4), bytes.get(7)), (Some(b'-'), Some(b'-'))) {
            return trimmed
                .parse::<Date>()
                .map_err(|_| AppError::bad_request(INVALID_DATE_MESSAGE));
        }
        return Err(AppError::bad_request(INVALID_DATE_MESSAGE));
    }
    if let Ok(dt) = trimmed.parse::<DateTime>() {
        return Ok(dt.date());
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Ok(ts.to_zoned_datetime(TimeZone::UTC).date());
    }
    Err(AppError::bad_request(INVALID_DATE_MESSAGE))
}
