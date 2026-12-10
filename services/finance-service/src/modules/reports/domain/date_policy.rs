use chrono::{Datelike, NaiveDate};
use chrono_tz::Tz;
use platform_core::error::AppError;

use crate::shared::date::today_jakarta;

const MAX_SEARCH_LENGTH: usize = 100;

pub fn resolve_date_range(
    from_date: Option<NaiveDate>,
    to_date: Option<NaiveDate>,
    tz: Tz,
) -> Result<(NaiveDate, NaiveDate), AppError> {
    let resolved_to = to_date.unwrap_or_else(|| today_jakarta(tz));
    let resolved_from = match from_date {
        Some(date) => date,
        None => NaiveDate::from_ymd_opt(resolved_to.year(), resolved_to.month(), 1)
            .ok_or_else(|| AppError::internal("Tanggal awal bulan tidak valid"))?,
    };
    if resolved_from > resolved_to {
        return Err(AppError::bad_request("fromDate tidak boleh setelah toDate"));
    }
    Ok((resolved_from, resolved_to))
}

#[must_use]
pub fn resolve_as_of_date(as_of_date: Option<NaiveDate>, tz: Tz) -> NaiveDate {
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
    use chrono_tz::Asia::Jakarta;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn resolves_default_first_day_of_month_and_rejects_inverted_range() -> TestResult {
        let to = NaiveDate::from_ymd_opt(2026, 12, 18).ok_or("d")?;
        let (from, resolved_to) = resolve_date_range(None, Some(to), Jakarta)?;
        assert_eq!(from, NaiveDate::from_ymd_opt(2026, 12, 1).ok_or("d")?);
        assert_eq!(resolved_to, to);

        let after = NaiveDate::from_ymd_opt(2026, 12, 20).ok_or("d")?;
        assert!(resolve_date_range(Some(after), Some(to), Jakarta).is_err());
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
