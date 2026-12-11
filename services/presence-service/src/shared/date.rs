use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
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

fn local_to_utc(ndt: DateTime, tz: &TimeZone) -> Timestamp {
    tz.to_timestamp(ndt).unwrap_or_else(|_| {
        TimeZone::UTC
            .to_timestamp(ndt)
            .unwrap_or(Timestamp::UNIX_EPOCH)
    })
}

pub fn parse_flexible_date(raw: &str) -> Result<Date, AppError> {
    let trimmed = raw.trim();
    if is_iso_date(trimmed)
        && let Ok(date) = trimmed.parse::<Date>()
    {
        return Ok(date);
    }
    if let Ok(dt) = trimmed.parse::<DateTime>() {
        return Ok(dt.date());
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Ok(ts.to_zoned_datetime(TimeZone::UTC).date());
    }
    Err(AppError::bad_request_code(
        "INVALID_DATE",
        format!("Format tanggal tidak valid '{raw}': gunakan YYYY-MM-DD atau RFC3339"),
    ))
}

pub fn parse_flexible_timestamp_bound(
    raw: &str,
    tz: &TimeZone,
    is_end: bool,
) -> Result<Timestamp, AppError> {
    let trimmed = raw.trim();
    if is_iso_date(trimmed) {
        let date = trimmed.parse::<Date>().map_err(|_| {
            AppError::bad_request_code("INVALID_DATE", format!("Tanggal tidak valid '{raw}'"))
        })?;
        let (start, end) = jakarta_day_range(date, tz);
        return Ok(if is_end { end } else { start });
    }
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Ok(ts);
    }
    Err(AppError::bad_request_code(
        "INVALID_DATE",
        format!("Format waktu tidak valid '{raw}': gunakan YYYY-MM-DD atau RFC3339"),
    ))
}

pub fn month_bounds(year: i32, month: u32) -> Result<(Date, Date), AppError> {
    if !(2000..=2100).contains(&year) || !(1..=12).contains(&month) {
        return Err(AppError::bad_request_code(
            "INVALID_PERIOD",
            "Tahun harus antara 2000..=2100 dan bulan antara 1..=12",
        ));
    }
    let year_i16 = i16::try_from(year)
        .map_err(|_| AppError::bad_request_code("INVALID_PERIOD", "Periode tidak valid"))?;
    let month_i8 = i8::try_from(month)
        .map_err(|_| AppError::bad_request_code("INVALID_PERIOD", "Periode tidak valid"))?;
    let first = Date::new(year_i16, month_i8, 1)
        .map_err(|_| AppError::bad_request_code("INVALID_PERIOD", "Periode tidak valid"))?;
    let last = first.last_of_month();
    Ok((first, last))
}

pub fn jakarta_day_range(date: Date, tz: &TimeZone) -> (Timestamp, Timestamp) {
    let start_naive = date.at(0, 0, 0, 0);
    let end_naive = date.at(23, 59, 59, 999_999_000);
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

pub fn minutes_of_day_in_tz(instant: Timestamp, tz: &TimeZone) -> i32 {
    let local = instant.to_zoned_datetime(tz.clone());
    i32::from(local.hour()) * 60 + i32::from(local.minute())
}

pub fn weekday_sunday_zero(date: Date) -> i32 {
    i32::from(date.weekday().to_sunday_zero_offset())
}
