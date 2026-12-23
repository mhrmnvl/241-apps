use jiff::civil::{Date, Time};
use platform_core::error::AppError;
use platform_core::time::parse_flexible_date;

pub fn parse_hh_mm(raw: &str) -> Result<Time, AppError> {
    let bytes = raw.as_bytes();
    if bytes.len() != 5
        || bytes[2] != b':'
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
    {
        return Err(AppError::bad_request(
            "Format waktu tidak valid, gunakan HH:mm",
        ));
    }
    let hour = i8::try_from((bytes[0] - b'0') * 10 + (bytes[1] - b'0'))
        .map_err(|_| AppError::bad_request("Waktu harus berada di antara 00:00 dan 23:59"))?;
    let minute = i8::try_from((bytes[3] - b'0') * 10 + (bytes[4] - b'0'))
        .map_err(|_| AppError::bad_request("Waktu harus berada di antara 00:00 dan 23:59"))?;
    Time::new(hour, minute, 0, 0)
        .map_err(|_| AppError::bad_request("Waktu harus berada di antara 00:00 dan 23:59"))
}

pub fn format_hh_mm(time: Time) -> String {
    time.strftime("%H:%M").to_string()
}

fn is_strict_iso_date(raw: &str) -> bool {
    raw.len() == 10
        && raw.bytes().enumerate().all(|(idx, byte)| match idx {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

pub fn require_date(raw: &str) -> Result<Date, AppError> {
    parse_flexible_date(raw).ok_or_else(|| {
        if is_strict_iso_date(raw.trim()) {
            AppError::bad_request("Tanggal tidak valid")
        } else {
            AppError::bad_request("Format tanggal tidak valid, gunakan YYYY-MM-DD")
        }
    })
}
