use jiff::civil::Date;
use service_kit::error::AppError;
use service_kit::time::parse_flexible_date;

pub fn require_date(raw: &str) -> Result<Date, AppError> {
    parse_flexible_date(raw).ok_or_else(|| AppError::bad_request("INVALID_DATE").with("value", raw))
}
