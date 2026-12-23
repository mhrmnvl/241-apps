use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::time::parse_flexible_date;

pub fn require_date(raw: &str) -> Result<Date, AppError> {
    parse_flexible_date(raw).ok_or_else(|| {
        AppError::bad_request("INVALID_DATE").with("value", &raw)
    })
}
