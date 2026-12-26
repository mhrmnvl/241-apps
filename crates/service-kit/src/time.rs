use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use jiff::tz::{TimeZone, offset};

use crate::error::AppError;

const EXCEL_UNIX_EPOCH_DAYS: i64 = 25_569;
const EXCEL_LOTUS_BUG_DAY: i64 = 60;
const EXCEL_MAX_SERIAL_DAYS: i64 = 2_958_465;
const SECONDS_PER_DAY: i64 = 86_400;

pub fn jakarta_tz() -> TimeZone {
    TimeZone::get("Asia/Jakarta").unwrap_or_else(|_| TimeZone::fixed(offset(7)))
}

pub fn jakarta_date(instant: Timestamp, tz: &TimeZone) -> Date {
    instant.to_zoned_datetime(tz.clone()).date()
}

pub fn today_jakarta(tz: &TimeZone) -> Date {
    jakarta_date(Timestamp::now(), tz)
}

pub fn parse_flexible_date(raw: &str) -> Option<Date> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if bytes.get(4) != Some(&b'-') || bytes.get(7) != Some(&b'-') {
        return None;
    }
    if let Ok(instant) = trimmed.parse::<Timestamp>() {
        return Some(jakarta_date(instant, &jakarta_tz()));
    }
    trimmed.parse::<DateTime>().ok().map(DateTime::date)
}

pub fn check_date_range(start: Date, end: Date, max_days: i64) -> Result<(), AppError> {
    if end < start {
        return Err(AppError::bad_request("END_DATE_BEFORE_START"));
    }
    if i64::from((end - start).get_days()) >= max_days {
        return Err(AppError::bad_request("DATE_RANGE_TOO_LARGE").with("max", max_days));
    }
    Ok(())
}

fn excel_days_to_ymd(days: i64) -> Option<(i64, i64, i64)> {
    if !(1..=EXCEL_MAX_SERIAL_DAYS).contains(&days) || days == EXCEL_LOTUS_BUG_DAY {
        return None;
    }
    let unix_days = if days < EXCEL_LOTUS_BUG_DAY {
        days - (EXCEL_UNIX_EPOCH_DAYS - 1)
    } else {
        days - EXCEL_UNIX_EPOCH_DAYS
    };
    let z = unix_days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 {
        year += 1;
    }
    Some((year, month, day))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Excel serial days and day seconds are bounded well within i64"
)]
fn split_excel_serial(serial: f64) -> Option<(i64, i64)> {
    if !serial.is_finite() || serial < 1.0 || serial >= 2_958_466.0 {
        return None;
    }
    let mut days = serial.trunc() as i64;
    let mut secs = (serial.fract() * 86_400.0).round() as i64;
    if secs >= SECONDS_PER_DAY {
        days += 1;
        secs = 0;
    }
    Some((days, secs))
}

pub fn excel_days_to_iso_date(days: i64) -> Option<String> {
    let (year, month, day) = excel_days_to_ymd(days)?;
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

pub fn excel_serial_to_iso_date(serial: f64) -> Option<String> {
    let (days, _) = split_excel_serial(serial)?;
    excel_days_to_iso_date(days)
}

pub fn excel_serial_to_iso_datetime(serial: f64) -> Option<String> {
    let (days, secs) = split_excel_serial(serial)?;
    let (year, month, day) = excel_days_to_ymd(days)?;
    let hour = secs / 3_600;
    let minute = (secs % 3_600) / 60;
    let second = secs % 60;
    Some(format!(
        "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_excel_serial_dates_across_1900_bug_and_modern_dates() {
        assert_eq!(excel_days_to_iso_date(1).as_deref(), Some("1900-01-01"));
        assert_eq!(excel_days_to_iso_date(59).as_deref(), Some("1900-02-28"));
        assert_eq!(excel_days_to_iso_date(60), None);
        assert_eq!(excel_days_to_iso_date(61).as_deref(), Some("1900-03-01"));
        assert_eq!(
            excel_days_to_iso_date(25_569).as_deref(),
            Some("1970-01-01")
        );
        assert_eq!(
            excel_serial_to_iso_date(44_927.0).as_deref(),
            Some("2023-01-01")
        );
        assert_eq!(
            excel_serial_to_iso_datetime(44_927.5).as_deref(),
            Some("2023-01-01 12:00:00")
        );
        assert_eq!(excel_serial_to_iso_date(0.5), None);
        assert_eq!(excel_serial_to_iso_date(f64::NAN), None);
    }
}
