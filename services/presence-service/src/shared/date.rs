use chrono::offset::LocalResult;
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Utc};
use chrono_tz::Tz;
use platform_core::error::AppError;

fn is_iso_date(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(idx, byte)| idx == 4 || idx == 7 || byte.is_ascii_digit())
}

fn local_to_utc(ndt: NaiveDateTime, tz: Tz) -> DateTime<Utc> {
    match tz.from_local_datetime(&ndt) {
        LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => dt.with_timezone(&Utc),
        LocalResult::None => Utc.from_utc_datetime(&ndt),
    }
}

pub fn parse_flexible_date(raw: &str) -> Result<NaiveDate, AppError> {
    let trimmed = raw.trim();
    if is_iso_date(trimmed)
        && let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
    {
        return Ok(date);
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.date_naive());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S%.f") {
        return Ok(ndt.date());
    }
    Err(AppError::bad_request_code(
        "INVALID_DATE",
        format!("Format tanggal tidak valid '{raw}': gunakan YYYY-MM-DD atau RFC3339"),
    ))
}

pub fn parse_flexible_timestamp_bound(
    raw: &str,
    tz: Tz,
    is_end: bool,
) -> Result<DateTime<Utc>, AppError> {
    let trimmed = raw.trim();
    if is_iso_date(trimmed) {
        let date = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").map_err(|_| {
            AppError::bad_request_code("INVALID_DATE", format!("Tanggal tidak valid '{raw}'"))
        })?;
        let (start, end) = jakarta_day_range(date, tz);
        return Ok(if is_end { end } else { start });
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.with_timezone(&Utc));
    }
    Err(AppError::bad_request_code(
        "INVALID_DATE",
        format!("Format waktu tidak valid '{raw}': gunakan YYYY-MM-DD atau RFC3339"),
    ))
}

pub fn month_bounds(year: i32, month: u32) -> Result<(NaiveDate, NaiveDate), AppError> {
    if !(2000..=2100).contains(&year) || !(1..=12).contains(&month) {
        return Err(AppError::bad_request_code(
            "INVALID_PERIOD",
            "Tahun harus antara 2000..=2100 dan bulan antara 1..=12",
        ));
    }
    let first = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| AppError::bad_request_code("INVALID_PERIOD", "Periode tidak valid"))?;
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let last = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .and_then(|d| d.pred_opt())
        .ok_or_else(|| AppError::bad_request_code("INVALID_PERIOD", "Periode tidak valid"))?;
    Ok((first, last))
}

pub fn jakarta_day_range(date: NaiveDate, tz: Tz) -> (DateTime<Utc>, DateTime<Utc>) {
    let start_naive = date.and_time(NaiveTime::MIN);
    let end_time = NaiveTime::from_hms_micro_opt(23, 59, 59, 999_999).unwrap_or(NaiveTime::MIN);
    let end_naive = date.and_time(end_time);
    (local_to_utc(start_naive, tz), local_to_utc(end_naive, tz))
}

pub fn parse_hhmm(raw: &str) -> Result<i32, AppError> {
    let bytes = raw.as_bytes();
    if bytes.len() != 5
        || bytes[2] != b':'
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
    {
        return Err(AppError::bad_request_code(
            "INVALID_TIME",
            "Format waktu harus HH:mm",
        ));
    }
    let hour = i32::from((bytes[0] - b'0') * 10 + (bytes[1] - b'0'));
    let minute = i32::from((bytes[3] - b'0') * 10 + (bytes[4] - b'0'));
    if hour > 23 || minute > 59 {
        return Err(AppError::bad_request_code(
            "INVALID_TIME",
            "Waktu harus berada di antara 00:00 dan 23:59",
        ));
    }
    Ok(hour * 60 + minute)
}

pub fn minutes_of_day_in_tz(instant: DateTime<Utc>, tz: Tz) -> i32 {
    let local = instant.with_timezone(&tz);
    i32::try_from(local.hour() * 60 + local.minute()).unwrap_or(0)
}

pub fn weekday_sunday_zero(date: NaiveDate) -> i32 {
    i32::try_from(date.weekday().num_days_from_sunday()).unwrap_or(0)
}
