use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::time::parse_flexible_date;

pub fn require_date(raw: &str) -> Result<Date, AppError> {
    parse_flexible_date(raw).ok_or_else(|| {
        AppError::bad_request_code(
            "INVALID_DATE",
            format!("Invalid date '{raw}': expected YYYY-MM-DD or RFC 3339 timestamp"),
        )
    })
}
