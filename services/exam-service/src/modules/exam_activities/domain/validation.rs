use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::ExamPackageStatus;

use super::{ActivityStatus, ExamDeliveryMode, ExamOfflineKind};

pub const MAX_DURATION_MINUTES: i32 = 24 * 60;

pub struct CreateValidationInput<'a> {
    pub duration_minutes: i32,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
    pub package_id: Option<Uuid>,
    pub classroom_ids: &'a [Uuid],
    pub max_score: Option<f64>,
}

pub fn validate_create_activity(input: &CreateValidationInput<'_>) -> Result<f64, ExamError> {
    if !(1..=MAX_DURATION_MINUTES).contains(&input.duration_minutes) {
        return Err(ExamError::bad_request("Durasi kegiatan tidak masuk akal"));
    }
    if input.ends_at <= input.starts_at {
        return Err(ExamError::bad_request("Jendela kegiatan tidak masuk akal"));
    }
    let max_score = input.max_score.unwrap_or(100.0);
    if input.delivery_mode == ExamDeliveryMode::Offline {
        if input.offline_kind.is_none() {
            return Err(ExamError::bad_request(
                "Jenis kegiatan Offline wajib dipilih",
            ));
        }
        if input.package_id.is_some() {
            return Err(ExamError::bad_request(
                "Kegiatan Offline tidak memakai paket soal",
            ));
        }
        if !max_score.is_finite()
            || max_score.fract() != 0.0
            || !(1.0..=1000.0).contains(&max_score)
        {
            return Err(ExamError::bad_request("Nilai maksimal harus 1 sampai 1000"));
        }
        return Ok(max_score);
    }
    if input.package_id.is_some() && input.classroom_ids.is_empty() {
        return Err(ExamError::bad_request("Pilih minimal satu kelas"));
    }
    Ok(100.0)
}

pub fn assert_package_status_ready(status: Option<ExamPackageStatus>) -> Result<(), ExamError> {
    match status {
        None => Err(ExamError::not_found("Paket soal tidak ditemukan")),
        Some(ExamPackageStatus::Approved | ExamPackageStatus::Locked) => Ok(()),
        Some(_) => Err(ExamError::unprocessable(
            "Paket soal belum disetujui. Ajukan dan minta persetujuan dulu",
        )),
    }
}

pub fn assert_can_attach_package(
    delivery_mode: ExamDeliveryMode,
    current_package_id: Option<Uuid>,
) -> Result<(), ExamError> {
    if delivery_mode == ExamDeliveryMode::Offline {
        return Err(ExamError::conflict(
            "OFFLINE_NO_PACKAGE",
            "Kegiatan Offline tidak memakai paket soal",
        ));
    }
    if current_package_id.is_some() {
        return Err(ExamError::conflict(
            "ACTIVITY_HAS_PACKAGE",
            "Kegiatan sudah memiliki paket soal",
        ));
    }
    Ok(())
}

pub fn assert_status_transition_allowed(
    delivery_mode: ExamDeliveryMode,
    package_id: Option<Uuid>,
    next_status: ActivityStatus,
) -> Result<(), ExamError> {
    if delivery_mode == ExamDeliveryMode::Online
        && package_id.is_none()
        && next_status == ActivityStatus::Active
    {
        return Err(ExamError::unprocessable("Pasang paket soal dulu"));
    }
    Ok(())
}

fn is_iso_date_format(value: &str) -> bool {
    let b = value.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

pub fn parse_jakarta_day_range(
    date_str: &str,
    tz: Tz,
) -> Result<(DateTime<Utc>, DateTime<Utc>), ExamError> {
    if !is_iso_date_format(date_str) {
        return Err(ExamError::bad_request("Tanggal tidak valid"));
    }
    let date = NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|_| ExamError::bad_request("Tanggal tidak valid"))?;
    let next_date = date + Duration::days(1);
    let from_local = date
        .and_hms_opt(0, 0, 0)
        .and_then(|dt| tz.from_local_datetime(&dt).earliest())
        .ok_or_else(|| ExamError::bad_request("Tanggal tidak valid"))?;
    let to_local = next_date
        .and_hms_opt(0, 0, 0)
        .and_then(|dt| tz.from_local_datetime(&dt).earliest())
        .ok_or_else(|| ExamError::bad_request("Tanggal tidak valid"))?;
    Ok((from_local.with_timezone(&Utc), to_local.with_timezone(&Utc)))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::{TimeZone, Utc};
    use chrono_tz::Asia::Jakarta;

    use super::*;

    fn ts(year: i32, month: u32, day: u32, hour: u32, min: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, min, 0)
            .single()
            .unwrap_or_else(Utc::now)
    }

    #[test]
    fn validates_package_attach_and_status_readiness() {
        assert!(matches!(
            assert_can_attach_package(ExamDeliveryMode::Offline, None),
            Err(ExamError::Platform(ref err)) if err.status_code() == StatusCode::CONFLICT
        ));
        assert!(matches!(
            assert_can_attach_package(ExamDeliveryMode::Online, Some(Uuid::new_v4())),
            Err(ExamError::Platform(ref err)) if err.status_code() == StatusCode::CONFLICT
        ));
        assert!(assert_can_attach_package(ExamDeliveryMode::Online, None).is_ok());

        assert!(matches!(
            assert_package_status_ready(None),
            Err(ExamError::Platform(ref err)) if err.status_code() == StatusCode::NOT_FOUND
        ));
        assert!(matches!(
            assert_package_status_ready(Some(ExamPackageStatus::Draft)),
            Err(ExamError::Unprocessable { code: None, .. })
        ));
        assert!(assert_package_status_ready(Some(ExamPackageStatus::Approved)).is_ok());
        assert!(assert_package_status_ready(Some(ExamPackageStatus::Locked)).is_ok());
    }

    #[test]
    fn validates_status_transitions() {
        assert!(matches!(
            assert_status_transition_allowed(
                ExamDeliveryMode::Online,
                None,
                ActivityStatus::Active
            ),
            Err(ExamError::Unprocessable { code: None, .. })
        ));
        assert!(
            assert_status_transition_allowed(
                ExamDeliveryMode::Online,
                None,
                ActivityStatus::Scheduled
            )
            .is_ok()
        );
        assert!(
            assert_status_transition_allowed(
                ExamDeliveryMode::Offline,
                None,
                ActivityStatus::Active
            )
            .is_ok()
        );
        assert!(
            assert_status_transition_allowed(
                ExamDeliveryMode::Online,
                Some(Uuid::new_v4()),
                ActivityStatus::Closed
            )
            .is_ok()
        );
    }

    #[test]
    fn validates_offline_create_bounds() {
        let bad_offline = CreateValidationInput {
            duration_minutes: 60,
            starts_at: ts(2026, 11, 10, 1, 0),
            ends_at: ts(2026, 11, 10, 3, 0),
            delivery_mode: ExamDeliveryMode::Offline,
            offline_kind: None,
            package_id: None,
            classroom_ids: &[],
            max_score: Some(100.0),
        };
        assert_eq!(
            validate_create_activity(&bad_offline)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        let bad_score = CreateValidationInput {
            offline_kind: Some(ExamOfflineKind::Written),
            max_score: Some(10.5),
            ..bad_offline
        };
        assert_eq!(
            validate_create_activity(&bad_score)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        let ok_offline = CreateValidationInput {
            offline_kind: Some(ExamOfflineKind::Practical),
            max_score: Some(40.0),
            ..bad_offline
        };
        assert_eq!(validate_create_activity(&ok_offline).ok(), Some(40.0));
    }

    #[test]
    fn parses_jakarta_day_range_and_rejects_impossible_dates() {
        let range = parse_jakarta_day_range("2026-11-10", Jakarta);
        assert_eq!(
            range.ok(),
            Some((ts(2026, 11, 9, 17, 0), ts(2026, 11, 10, 17, 0)))
        );
        assert!(parse_jakarta_day_range("2028-02-29", Jakarta).is_ok());
        for bad in [
            "2026-02-29",
            "2026-02-31",
            "2026-13-45",
            "garbage",
            "2026-1-1",
        ] {
            assert_eq!(
                parse_jakarta_day_range(bad, Jakarta)
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
    }
}
