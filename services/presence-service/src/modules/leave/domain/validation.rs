use chrono::NaiveDate;
use platform_core::error::AppError;

use crate::shared::error::PresenceHttpError;

pub const MIN_LEAVE_TYPE_NAME_LEN: usize = 2;
pub const MAX_LEAVE_TYPE_NAME_LEN: usize = 100;
pub const MIN_ANNUAL_QUOTA: i32 = 1;
pub const MAX_ANNUAL_QUOTA: i32 = 365;
pub const MAX_LEAVE_SPAN_DAYS: i64 = 366;
pub const MIN_REASON_LEN: usize = 3;
pub const MAX_LEAVE_REASON_LEN: usize = 1000;
pub const MAX_DECISION_REASON_LEN: usize = 255;
pub const MIN_YEAR: i32 = 2000;
pub const MAX_YEAR: i32 = 2100;

pub fn validate_leave_type_code(raw: &str) -> Result<String, AppError> {
    let bytes = raw.as_bytes();
    let valid_len = (2..=30).contains(&bytes.len());
    let valid_first = bytes.first().is_some_and(u8::is_ascii_uppercase);
    let valid_rest = bytes
        .iter()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_');
    if !valid_len || !valid_first || !valid_rest {
        return Err(AppError::bad_request_code(
            "INVALID_LEAVE_TYPE_CODE",
            "Kode jenis cuti harus 2..=30 karakter huruf kapital, angka, atau garis bawah",
        ));
    }
    Ok(raw.to_owned())
}

pub fn validate_leave_type_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(MIN_LEAVE_TYPE_NAME_LEN..=MAX_LEAVE_TYPE_NAME_LEN).contains(&len) {
        return Err(AppError::bad_request_code(
            "INVALID_LEAVE_TYPE_NAME",
            format!(
                "Nama jenis cuti harus antara {MIN_LEAVE_TYPE_NAME_LEN} hingga {MAX_LEAVE_TYPE_NAME_LEN} karakter"
            ),
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_quota_config(
    consumes_quota: bool,
    annual_quota: Option<i32>,
) -> Result<(), PresenceHttpError> {
    let coherent = match (consumes_quota, annual_quota) {
        (true, Some(q)) => (MIN_ANNUAL_QUOTA..=MAX_ANNUAL_QUOTA).contains(&q),
        (false, None) => true,
        (true, None) | (false, Some(_)) => false,
    };
    if !coherent {
        return Err(PresenceHttpError::unprocessable(
            "QUOTA_CONFIG_INVALID",
            "Konfigurasi kuota tahunan tidak valid",
        ));
    }
    Ok(())
}

pub fn validate_date_range(start: NaiveDate, end: NaiveDate) -> Result<(), AppError> {
    if end < start {
        return Err(AppError::bad_request_code(
            "INVALID_DATE_RANGE",
            "Tanggal selesai harus sama atau setelah tanggal mulai",
        ));
    }
    let span_days = (end - start).num_days() + 1;
    if span_days > MAX_LEAVE_SPAN_DAYS {
        return Err(AppError::bad_request_code(
            "DATE_RANGE_TOO_LARGE",
            format!("Rentang tanggal maksimal {MAX_LEAVE_SPAN_DAYS} hari"),
        ));
    }
    Ok(())
}

fn validate_trimmed_reason(raw: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(MIN_REASON_LEN..=max_len).contains(&len) {
        return Err(AppError::bad_request_code(
            "INVALID_REASON",
            format!("Alasan harus antara {MIN_REASON_LEN} hingga {max_len} karakter"),
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_leave_reason(raw: &str) -> Result<String, AppError> {
    validate_trimmed_reason(raw, MAX_LEAVE_REASON_LEN)
}

pub fn validate_decision_reason(raw: &str) -> Result<String, AppError> {
    validate_trimmed_reason(raw, MAX_DECISION_REASON_LEN)
}

pub fn validate_optional_year(year: Option<i32>) -> Result<Option<i32>, AppError> {
    if let Some(y) = year
        && !(MIN_YEAR..=MAX_YEAR).contains(&y)
    {
        return Err(AppError::bad_request_code(
            "INVALID_YEAR",
            format!("Tahun harus antara {MIN_YEAR} hingga {MAX_YEAR}"),
        ));
    }
    Ok(year)
}

pub fn check_quota_sufficiency(
    consumes_quota: bool,
    working_day_count: i32,
    quota: i32,
    used: i32,
) -> Result<(), PresenceHttpError> {
    if !consumes_quota {
        return Ok(());
    }
    let remaining = i64::from(quota) - i64::from(used);
    if i64::from(working_day_count) > remaining {
        return Err(PresenceHttpError::unprocessable(
            "INSUFFICIENT_QUOTA",
            "Sisa kuota cuti tahunan tidak mencukupi",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap_or(NaiveDate::MIN)
    }

    #[test]
    fn validates_leave_type_code_and_quota_coherence() {
        assert_eq!(
            validate_leave_type_code("ANNUAL_2").ok(),
            Some("ANNUAL_2".to_owned())
        );
        assert!(validate_leave_type_code("A").is_err());
        assert!(validate_leave_type_code("1ABC").is_err());
        assert!(validate_leave_type_code("abc").is_err());

        assert!(validate_quota_config(true, Some(12)).is_ok());
        assert!(validate_quota_config(false, None).is_ok());
        assert!(validate_quota_config(true, None).is_err());
        assert!(validate_quota_config(true, Some(0)).is_err());
        assert!(validate_quota_config(true, Some(366)).is_err());
        assert!(validate_quota_config(false, Some(5)).is_err());
    }

    #[test]
    fn validates_date_range_and_quota_sufficiency() {
        assert!(validate_date_range(d(2024, 1, 1), d(2024, 12, 31)).is_ok());
        assert!(validate_date_range(d(2026, 8, 10), d(2026, 8, 9)).is_err());
        assert!(validate_date_range(d(2026, 1, 1), d(2027, 1, 2)).is_err());

        assert!(check_quota_sufficiency(false, 10, 0, 0).is_ok());
        assert!(check_quota_sufficiency(true, 2, 3, 1).is_ok());
        assert!(check_quota_sufficiency(true, 3, 3, 1).is_err());
        assert!(check_quota_sufficiency(true, 1, 0, 0).is_err());
    }
}
