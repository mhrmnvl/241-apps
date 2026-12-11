use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Span, Timestamp};

const JAKARTA_END_OF_DAY_OFFSET_MS: i64 = 17 * 3_600_000 - 1;

pub fn admission_date_at(instant: Timestamp, tz: &TimeZone) -> Date {
    platform_core::time::jakarta_date(instant, tz)
}

pub fn admission_today(tz: &TimeZone) -> Date {
    platform_core::time::today_jakarta(tz)
}

pub fn date_to_utc_midnight(date: Date) -> Timestamp {
    TimeZone::UTC
        .to_timestamp(date.at(0, 0, 0, 0))
        .unwrap_or(Timestamp::UNIX_EPOCH)
}

pub fn end_of_day_jakarta(date: Date) -> Timestamp {
    date_to_utc_midnight(date) + SignedDuration::from_millis(JAKARTA_END_OF_DAY_OFFSET_MS)
}

pub fn add_months_clamped(date: Date, months: u32) -> Date {
    Span::new()
        .try_months(i64::from(months))
        .and_then(|span| date.checked_add(span))
        .unwrap_or(Date::MAX)
}

#[cfg(test)]
mod tests {
    use platform_core::time::jakarta_tz;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn converts_utc_instant_to_jakarta_calendar_date() -> TestResult {
        let tz = jakarta_tz();
        let instant: Timestamp = "2026-07-01T17:00:00Z".parse()?;
        let expected = jiff::civil::date(2026, 7, 2);
        assert_eq!(admission_date_at(instant, &tz), expected);

        let before: Timestamp = "2026-07-01T16:59:59Z".parse()?;
        let expected_before = jiff::civil::date(2026, 7, 1);
        assert_eq!(admission_date_at(before, &tz), expected_before);
        Ok(())
    }

    #[test]
    fn clamps_added_months_to_end_of_shorter_month() {
        let jan_31 = jiff::civil::date(2026, 1, 31);
        let feb_28 = jiff::civil::date(2026, 2, 28);
        assert_eq!(add_months_clamped(jan_31, 1), feb_28);
    }

    #[test]
    fn computes_end_of_day_jakarta_and_utc_midnight() -> TestResult {
        let sep_30 = jiff::civil::date(2026, 9, 30);
        let expected_eod = "2026-09-30T16:59:59.999Z".parse::<Timestamp>()?;
        assert_eq!(end_of_day_jakarta(sep_30), expected_eod);

        let expected_mid = "2026-09-30T00:00:00Z".parse::<Timestamp>()?;
        assert_eq!(date_to_utc_midnight(sep_30), expected_mid);
        Ok(())
    }
}
