use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::enums::FiscalPeriodStatus;

const MIN_YEAR: i32 = 2000;
const MAX_YEAR: i32 = 2100;
const MAX_REASON_LEN: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FiscalPeriod {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub status: FiscalPeriodStatus,
    pub closed_by_id: Option<Uuid>,
    pub closed_at: Option<Timestamp>,
    pub reopen_reason: Option<String>,
    pub reopened_by_id: Option<Uuid>,
    pub reopened_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub(crate) fn validate_period(year: i32, month: i32) -> Result<(), AppError> {
    if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "periodYear")
            .with("min", 2000)
            .with("max", 2100));
    }
    if !(1..=12).contains(&month) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "periodMonth")
            .with("min", 1)
            .with("max", 12));
    }
    Ok(())
}

pub(crate) fn validate_year_filter(year: Option<i32>) -> Result<Option<i32>, AppError> {
    if let Some(y) = year
        && !(MIN_YEAR..=MAX_YEAR).contains(&y)
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "year")
            .with("min", 2000)
            .with("max", 2100));
    }
    Ok(year)
}

pub(crate) fn validate_reopen_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "reopenReason"));
    }
    if trimmed.chars().count() > MAX_REASON_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "reopenReason")
            .with("max", 500));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn month_date_range(year: i32, month: i32) -> Result<(Date, Date), AppError> {
    validate_period(year, month)?;
    let year_i16 = i16::try_from(year).map_err(|_| AppError::bad_request("INVALID_PERIOD"))?;
    let month_i8 = i8::try_from(month).map_err(|_| AppError::bad_request("INVALID_PERIOD"))?;
    let start =
        Date::new(year_i16, month_i8, 1).map_err(|_| AppError::bad_request("INVALID_PERIOD"))?;
    let (next_year, next_month) = if month_i8 == 12 {
        (year_i16 + 1, 1)
    } else {
        (year_i16, month_i8 + 1)
    };
    let end =
        Date::new(next_year, next_month, 1).map_err(|_| AppError::bad_request("INVALID_PERIOD"))?;
    Ok((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_period_year_and_month_bounds() -> TestResult {
        validate_period(2000, 1)?;
        validate_period(2026, 12)?;
        validate_period(2100, 12)?;
        assert!(validate_period(1999, 12).is_err());
        assert!(validate_period(2101, 1).is_err());
        assert!(validate_period(2026, 0).is_err());
        assert!(validate_period(2026, 13).is_err());
        assert_eq!(validate_year_filter(None)?, None);
        assert_eq!(validate_year_filter(Some(2026))?, Some(2026));
        assert!(validate_year_filter(Some(1999)).is_err());
        Ok(())
    }

    #[test]
    fn validates_reopen_reason_trim_and_length() -> TestResult {
        assert_eq!(
            validate_reopen_reason("  Koreksi jurnal audit  ")?,
            "Koreksi jurnal audit"
        );
        assert!(validate_reopen_reason("   ").is_err());
        assert!(validate_reopen_reason(&"a".repeat(501)).is_err());
        assert_eq!(validate_reopen_reason(&"a".repeat(500))?.len(), 500);
        Ok(())
    }

    #[test]
    fn computes_month_date_range_including_december_rollover() -> TestResult {
        let (start, end) = month_date_range(2026, 4)?;
        assert_eq!(start, jiff::civil::date(2026, 4, 1));
        assert_eq!(end, jiff::civil::date(2026, 5, 1));

        let (dec_start, dec_end) = month_date_range(2026, 12)?;
        assert_eq!(dec_start, jiff::civil::date(2026, 12, 1));
        assert_eq!(dec_end, jiff::civil::date(2027, 1, 1));
        Ok(())
    }
}
