use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;

pub fn period_of_date(date: Date) -> (i32, i32, String) {
    let year = i32::from(date.year());
    let month = i32::from(date.month());
    let period_key = format!("{year:04}{month:02}");
    (year, month, period_key)
}

pub fn jakarta_date(instant: Timestamp, tz: &TimeZone) -> Date {
    platform_core::time::jakarta_date(instant, tz)
}

pub fn today_jakarta(tz: &TimeZone) -> Date {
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

pub fn parse_accounting_date(raw: &str) -> Result<Date, AppError> {
    let trimmed = raw.trim();
    if !is_strict_iso_date(trimmed) {
        return Err(AppError::bad_request("Format tanggal harus YYYY-MM-DD"));
    }
    trimmed
        .parse::<Date>()
        .map_err(|_| AppError::bad_request("Format tanggal harus YYYY-MM-DD"))
}

#[cfg(test)]
mod tests {
    use platform_core::time::jakarta_tz;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn jakarta_date_rolls_over_past_utc_1700() -> TestResult {
        let before =
            TimeZone::UTC.to_timestamp(jiff::civil::date(2026, 12, 7).at(16, 59, 59, 0))?;
        let after = TimeZone::UTC.to_timestamp(jiff::civil::date(2026, 12, 7).at(17, 30, 0, 0))?;
        assert_eq!(
            jakarta_date(before, &jakarta_tz()),
            jiff::civil::date(2026, 12, 7)
        );
        assert_eq!(
            jakarta_date(after, &jakarta_tz()),
            jiff::civil::date(2026, 12, 8)
        );
        Ok(())
    }

    #[test]
    fn period_of_date_formats_year_month_key() {
        let date = jiff::civil::date(2026, 3, 15);
        assert_eq!(period_of_date(date), (2026, 3, "202603".to_owned()));
        let dec = jiff::civil::date(2026, 12, 1);
        assert_eq!(period_of_date(dec), (2026, 12, "202612".to_owned()));
    }

    #[test]
    fn parse_accounting_date_requires_strict_iso_date() -> TestResult {
        assert_eq!(
            parse_accounting_date("2026-12-08")?,
            jiff::civil::date(2026, 12, 8)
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
