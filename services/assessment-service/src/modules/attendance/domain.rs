use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use uuid::Uuid;

pub(crate) fn parse_iso_date(raw: &str) -> Result<NaiveDate, AppError> {
    let trimmed = raw.trim();
    if let Ok(date) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d") {
        return Ok(date);
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.with_timezone(&Utc).date_naive());
    }
    Err(AppError::bad_request("Format tanggal tidak valid"))
}

pub(crate) fn date_to_utc_midnight(date: NaiveDate) -> Result<DateTime<Utc>, AppError> {
    date.and_hms_opt(0, 0, 0)
        .map(|naive| DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
        .ok_or_else(|| AppError::bad_request("Format tanggal tidak valid"))
}

pub(crate) fn validate_recap_range(
    month: Option<i32>,
    year: Option<i32>,
) -> Result<Option<(NaiveDate, NaiveDate)>, AppError> {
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
    let month_u32 = u32::try_from(m).map_err(|_| AppError::bad_request("Bulan tidak valid"))?;
    let start = NaiveDate::from_ymd_opt(y, month_u32, 1)
        .ok_or_else(|| AppError::bad_request("Tanggal rekap tidak valid"))?;
    let (next_y, next_m) = if m == 12 {
        (y + 1, 1)
    } else {
        (y, month_u32 + 1)
    };
    let end = NaiveDate::from_ymd_opt(next_y, next_m, 1)
        .and_then(|first| first.pred_opt())
        .ok_or_else(|| AppError::bad_request("Tanggal rekap tidak valid"))?;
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
                "Duplicate enrollmentId in bulk attendance records",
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
                if s == NaiveDate::from_ymd_opt(2024, 2, 1).unwrap_or_default()
                    && e == NaiveDate::from_ymd_opt(2024, 2, 29).unwrap_or_default()
        ));
    }

    #[test]
    fn bulk_ids_validator_rejects_empty_and_duplicates() {
        let id = Uuid::new_v4();
        assert!(validate_bulk_enrollment_ids(&[]).is_err());
        assert!(validate_bulk_enrollment_ids(&[id, id]).is_err());
        assert_eq!(validate_bulk_enrollment_ids(&[id]).ok(), Some(vec![id]));
    }
}
