use chrono::{DateTime, Months, NaiveDate, NaiveTime, TimeDelta, Utc};
use chrono_tz::Tz;

const JAKARTA_END_OF_DAY_OFFSET_MS: i64 = 17 * 3_600_000 - 1;

pub fn admission_date_at(instant: DateTime<Utc>, tz: Tz) -> NaiveDate {
    platform_core::time::jakarta_date(instant, tz)
}

pub fn admission_today(tz: Tz) -> NaiveDate {
    platform_core::time::today_jakarta(tz)
}

pub fn date_to_utc_midnight(date: NaiveDate) -> DateTime<Utc> {
    date.and_time(NaiveTime::MIN).and_utc()
}

pub fn end_of_day_jakarta(date: NaiveDate) -> DateTime<Utc> {
    date_to_utc_midnight(date) + TimeDelta::milliseconds(JAKARTA_END_OF_DAY_OFFSET_MS)
}

pub fn add_months_clamped(date: NaiveDate, months: u32) -> NaiveDate {
    date.checked_add_months(Months::new(months))
        .unwrap_or(NaiveDate::MAX)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use chrono_tz::Asia::Jakarta;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn converts_utc_instant_to_jakarta_calendar_date() -> TestResult {
        let instant = Utc
            .with_ymd_and_hms(2026, 7, 1, 17, 0, 0)
            .single()
            .ok_or("invalid instant")?;
        let expected = NaiveDate::from_ymd_opt(2026, 7, 2).ok_or("invalid date")?;
        assert_eq!(admission_date_at(instant, Jakarta), expected);

        let before = Utc
            .with_ymd_and_hms(2026, 7, 1, 16, 59, 59)
            .single()
            .ok_or("invalid instant")?;
        let expected_before = NaiveDate::from_ymd_opt(2026, 7, 1).ok_or("invalid date")?;
        assert_eq!(admission_date_at(before, Jakarta), expected_before);
        Ok(())
    }

    #[test]
    fn clamps_added_months_to_end_of_shorter_month() -> TestResult {
        let jan_31 = NaiveDate::from_ymd_opt(2026, 1, 31).ok_or("invalid date")?;
        let feb_28 = NaiveDate::from_ymd_opt(2026, 2, 28).ok_or("invalid date")?;
        assert_eq!(add_months_clamped(jan_31, 1), feb_28);
        Ok(())
    }

    #[test]
    fn computes_end_of_day_jakarta_and_utc_midnight() -> TestResult {
        let sep_30 = NaiveDate::from_ymd_opt(2026, 9, 30).ok_or("invalid date")?;
        let expected_eod = "2026-09-30T16:59:59.999Z".parse::<DateTime<Utc>>()?;
        assert_eq!(end_of_day_jakarta(sep_30), expected_eod);

        let expected_mid = "2026-09-30T00:00:00Z".parse::<DateTime<Utc>>()?;
        assert_eq!(date_to_utc_midnight(sep_30), expected_mid);
        Ok(())
    }
}
