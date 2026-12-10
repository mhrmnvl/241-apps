use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use platform_core::error::AppError;

pub fn period_of_date(date: NaiveDate) -> (i32, i32, String) {
    let year = date.year();
    let month = date.month().cast_signed();
    let period_key = format!("{year:04}{month:02}");
    (year, month, period_key)
}

pub fn jakarta_date(instant: DateTime<Utc>, tz: Tz) -> NaiveDate {
    platform_core::time::jakarta_date(instant, tz)
}

pub fn today_jakarta(tz: Tz) -> NaiveDate {
    platform_core::time::today_jakarta(tz)
}

fn is_strict_iso_date(raw: &str) -> bool {
    matches!(
        raw.as_bytes(),
        [y0, y1, y2, y3, b'-', m0, m1, b'-', d0, d1]
            if [y0, y1, y2, y3, m0, m1, d0, d1]
                .into_iter()
                .all(u8::is_ascii_digit)
    )
}

pub fn parse_accounting_date(raw: &str) -> Result<NaiveDate, AppError> {
    let trimmed = raw.trim();
    if !is_strict_iso_date(trimmed) {
        return Err(AppError::bad_request("Format tanggal harus YYYY-MM-DD"));
    }
    NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Format tanggal harus YYYY-MM-DD"))
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use chrono_tz::Asia::Jakarta;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn jakarta_date_rolls_over_past_utc_1700() -> TestResult {
        let before = Utc
            .with_ymd_and_hms(2026, 12, 7, 16, 59, 59)
            .single()
            .ok_or("invalid timestamp")?;
        let after = Utc
            .with_ymd_and_hms(2026, 12, 7, 17, 30, 0)
            .single()
            .ok_or("invalid timestamp")?;
        assert_eq!(
            jakarta_date(before, Jakarta),
            NaiveDate::from_ymd_opt(2026, 12, 7).ok_or("invalid date")?
        );
        assert_eq!(
            jakarta_date(after, Jakarta),
            NaiveDate::from_ymd_opt(2026, 12, 8).ok_or("invalid date")?
        );
        Ok(())
    }

    #[test]
    fn period_of_date_formats_year_month_key() -> TestResult {
        let date = NaiveDate::from_ymd_opt(2026, 3, 15).ok_or("invalid date")?;
        assert_eq!(period_of_date(date), (2026, 3, "202603".to_owned()));
        let dec = NaiveDate::from_ymd_opt(2026, 12, 1).ok_or("invalid date")?;
        assert_eq!(period_of_date(dec), (2026, 12, "202612".to_owned()));
        Ok(())
    }

    #[test]
    fn parse_accounting_date_requires_strict_iso_date() -> TestResult {
        assert_eq!(
            parse_accounting_date("2026-12-08")?,
            NaiveDate::from_ymd_opt(2026, 12, 8).ok_or("invalid date")?
        );
        assert!(parse_accounting_date("2026-1-8").is_err());
        assert!(parse_accounting_date("+2026-1-08").is_err());
        assert!(parse_accounting_date("-2026-1-08").is_err());
        assert!(parse_accounting_date("2026/12/08").is_err());
        assert!(parse_accounting_date("2026-01- 8").is_err());
        assert!(parse_accounting_date("2026-12-08T00:00:00Z").is_err());
        assert!(parse_accounting_date("2026-02-30").is_err());
        Ok(())
    }
}
