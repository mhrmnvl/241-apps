use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;

use crate::shared::date::today_jakarta;

const MAX_SEARCH_LENGTH: usize = 100;

pub fn resolve_date_range(
    from_date: Option<Date>,
    to_date: Option<Date>,
    tz: &TimeZone,
) -> Result<(Date, Date), AppError> {
    let resolved_to = to_date.unwrap_or_else(|| today_jakarta(tz));
    let resolved_from = from_date.unwrap_or_else(|| resolved_to.first_of_month());
    if resolved_from > resolved_to {
        return Err(AppError::bad_request("fromDate tidak boleh setelah toDate"));
    }
    Ok((resolved_from, resolved_to))
}

#[must_use]
pub fn resolve_as_of_date(as_of_date: Option<Date>, tz: &TimeZone) -> Date {
    as_of_date.unwrap_or_else(|| today_jakarta(tz))
}

pub fn validate_optional_search(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LENGTH {
        return Err(AppError::bad_request(
            "Parameter pencarian maksimal 100 karakter",
        ));
    }
    Ok(Some(trimmed.to_owned()))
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

    #[test]
    fn validates_optional_search_length() -> TestResult {
        assert_eq!(validate_optional_search(Some("   "))?, None);
        assert_eq!(
            validate_optional_search(Some(" Ahmad "))?,
            Some("Ahmad".to_owned())
        );
        let long = "a".repeat(101);
        assert!(validate_optional_search(Some(&long)).is_err());
        Ok(())
    }
}
