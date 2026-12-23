use std::collections::HashSet;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::parse_flexible_date;
use uuid::Uuid;

pub(crate) fn parse_iso_date(raw: &str) -> Result<Date, AppError> {
    parse_flexible_date(raw).ok_or_else(|| AppError::bad_request("Format tanggal tidak valid"))
}

pub(crate) fn date_to_utc_midnight(date: Date) -> Result<Timestamp, AppError> {
    TimeZone::UTC
        .to_timestamp(date.at(0, 0, 0, 0))
        .map_err(|_| AppError::bad_request("Format tanggal tidak valid"))
}

pub(crate) fn validate_recap_range(
    month: Option<i32>,
    year: Option<i32>,
) -> Result<Option<(Date, Date)>, AppError> {
    if let Some(m) = month
        && !(1..=12).contains(&m)
    {
        return Err(AppError::bad_request("Bulan harus antara 1 sampai 12"));
    }
    if let Some(y) = year
        && !(1900..=9999).contains(&y)
    {
        return Err(AppError::bad_request("Tahun tidak valid"));
    }
    let (Some(m), Some(y)) = (month, year) else {
        return Ok(None);
    };
    let year_i16 = i16::try_from(y).map_err(|_| AppError::bad_request("Tahun tidak valid"))?;
    let month_i8 = i8::try_from(m).map_err(|_| AppError::bad_request("Bulan tidak valid"))?;
    let start = Date::new(year_i16, month_i8, 1)
        .map_err(|_| AppError::bad_request("Tanggal rekap tidak valid"))?;
    let end = start.last_of_month();
    Ok(Some((start, end)))
}

pub(crate) fn resolve_enrollment_filter(
    enrollment_id: Option<Uuid>,
    scoped_ids: Option<&[Uuid]>,
) -> Option<Vec<Uuid>> {
    match (scoped_ids, enrollment_id) {
        (None, None) => None,
        (None, Some(eid)) => Some(vec![eid]),
        (Some(ids), None) => Some(ids.to_vec()),
        (Some(ids), Some(eid)) => {
            if ids.contains(&eid) {
                Some(vec![eid])
            } else {
                Some(Vec::new())
            }
        }
    }
}

pub(crate) fn validate_bulk_enrollment_ids(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.is_empty() {
        return Err(AppError::bad_request(
            "Minimal satu data kehadiran harus dikirim",
        ));
    }
    let mut seen = HashSet::with_capacity(ids.len());
    for &id in ids {
        if !seen.insert(id) {
            return Err(AppError::bad_request(
                "Siswa yang sama tercantum lebih dari sekali dalam presensi",
            ));
        }
    }
    Ok(ids.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_and_recap_range_validators_reject_invalid_inputs() {
        assert!(parse_iso_date("2026-08-10").is_ok());
        assert!(parse_iso_date("2026-08-10T00:00:00Z").is_ok());
        assert!(parse_iso_date("bad").is_err());
        assert!(validate_recap_range(Some(0), Some(2026)).is_err());
        assert!(validate_recap_range(Some(13), Some(2026)).is_err());
        let feb = validate_recap_range(Some(2), Some(2024));
        assert!(matches!(
            feb,
            Ok(Some((s, e)))
                if s == jiff::civil::date(2024, 2, 1)
                    && e == jiff::civil::date(2024, 2, 29)
        ));
    }

    #[test]
    fn timestamps_keep_their_wib_date() {
        let parsed = parse_iso_date("2026-12-21T17:30:00Z").ok();
        assert_eq!(parsed, Some(jiff::civil::date(2026, 12, 22)));
    }

    #[test]
    fn bulk_ids_validator_rejects_empty_and_duplicates() {
        let id = Uuid::new_v4();
        assert!(validate_bulk_enrollment_ids(&[]).is_err());
        assert!(validate_bulk_enrollment_ids(&[id, id]).is_err());
        assert_eq!(validate_bulk_enrollment_ids(&[id]).ok(), Some(vec![id]));
    }
}
