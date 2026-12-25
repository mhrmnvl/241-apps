use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;

use crate::shared::date::today_jakarta;

pub(crate) fn resolve_date_range(
    from_date: Option<Date>,
    to_date: Option<Date>,
    tz: &TimeZone,
) -> Result<(Date, Date), AppError> {
    let resolved_to = to_date.unwrap_or_else(|| today_jakarta(tz));
    let resolved_from = from_date.unwrap_or_else(|| resolved_to.first_of_month());
    if resolved_from > resolved_to {
        return Err(AppError::bad_request("FROM_DATE_AFTER_TO_DATE"));
    }
    Ok((resolved_from, resolved_to))
}

#[must_use]
pub(crate) fn resolve_as_of_date(as_of_date: Option<Date>, tz: &TimeZone) -> Date {
    as_of_date.unwrap_or_else(|| today_jakarta(tz))
}

#[cfg(test)]
mod tests {
    use platform_core::time::jakarta_tz;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn resolves_default_first_day_of_month_and_rejects_inverted_range() -> TestResult {
        let to = jiff::civil::date(2026, 12, 18);
        let (from, resolved_to) = resolve_date_range(None, Some(to), &jakarta_tz())?;
        assert_eq!(from, jiff::civil::date(2026, 12, 1));
        assert_eq!(resolved_to, to);

        let after = jiff::civil::date(2026, 12, 20);
        assert!(resolve_date_range(Some(after), Some(to), &jakarta_tz()).is_err());
        Ok(())
    }
}
