use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_packages::ExamPackageStatus;

use super::{ActivityStatus, ExamDeliveryMode, ExamOfflineKind};

pub const MAX_DURATION_MINUTES: i32 = 24 * 60;

pub struct CreateValidationInput<'a> {
    pub duration_minutes: i32,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
    pub package_id: Option<Uuid>,
    pub classroom_ids: &'a [Uuid],
    pub max_score: Option<f64>,
}

pub fn validate_create_activity(input: &CreateValidationInput<'_>) -> Result<f64, AppError> {
    if !(1..=MAX_DURATION_MINUTES).contains(&input.duration_minutes) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "durationMinutes")
            .with("min", 1)
            .with("max", MAX_DURATION_MINUTES));
    }
    if input.ends_at <= input.starts_at {
        return Err(AppError::bad_request("END_TIME_BEFORE_START"));
    }
    let max_score = input.max_score.unwrap_or(100.0);
    if input.delivery_mode == ExamDeliveryMode::Offline {
        if input.offline_kind.is_none() {
            return Err(AppError::bad_request("OFFLINE_KIND_REQUIRED"));
        }
        if input.package_id.is_some() {
            return Err(AppError::bad_request("OFFLINE_NO_PACKAGE"));
        }
        if !max_score.is_finite()
            || max_score.fract() != 0.0
            || !(1.0..=1000.0).contains(&max_score)
        {
            return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
                .with("field", "maxScore")
                .with("min", 1)
                .with("max", 1000));
        }
        return Ok(max_score);
    }
    if input.package_id.is_some() && input.classroom_ids.is_empty() {
        return Err(AppError::bad_request("NO_CLASSROOM_SELECTED"));
    }
    Ok(100.0)
}

pub fn assert_package_status_ready(status: Option<ExamPackageStatus>) -> Result<(), AppError> {
    match status {
        None => Err(AppError::not_found("EXAM_PACKAGE_NOT_FOUND")),
        Some(ExamPackageStatus::Approved | ExamPackageStatus::Locked) => Ok(()),
        Some(_) => Err(AppError::unprocessable("PACKAGE_NOT_APPROVED")),
    }
}

pub fn assert_can_attach_package(
    delivery_mode: ExamDeliveryMode,
    current_package_id: Option<Uuid>,
) -> Result<(), AppError> {
    if delivery_mode == ExamDeliveryMode::Offline {
        return Err(AppError::conflict("OFFLINE_NO_PACKAGE"));
    }
    if current_package_id.is_some() {
        return Err(AppError::conflict("ACTIVITY_HAS_PACKAGE"));
    }
    Ok(())
}

pub fn assert_status_transition_allowed(
    delivery_mode: ExamDeliveryMode,
    package_id: Option<Uuid>,
    next_status: ActivityStatus,
) -> Result<(), AppError> {
    if delivery_mode == ExamDeliveryMode::Online
        && package_id.is_none()
        && next_status == ActivityStatus::Active
    {
        return Err(AppError::unprocessable("PACKAGE_REQUIRED"));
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
    tz: &TimeZone,
) -> Result<(Timestamp, Timestamp), AppError> {
    if !is_iso_date_format(date_str) {
        return Err(AppError::bad_request("INVALID_DATE"));
    }
    let date = date_str
        .parse::<Date>()
        .map_err(|_| AppError::bad_request("INVALID_DATE"))?;
    let next_date = date
        .tomorrow()
        .map_err(|_| AppError::bad_request("INVALID_DATE"))?;
    let from = tz
        .to_timestamp(date.at(0, 0, 0, 0))
        .map_err(|_| AppError::bad_request("INVALID_DATE"))?;
    let to = tz
        .to_timestamp(next_date.at(0, 0, 0, 0))
        .map_err(|_| AppError::bad_request("INVALID_DATE"))?;
    Ok((from, to))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use jiff::Timestamp;
    use platform_core::time::jakarta_tz;

    use super::*;

    fn ts(year: i16, month: i8, day: i8, hour: i8, min: i8) -> Timestamp {
        TimeZone::UTC
            .to_timestamp(
                Date::new(year, month, day)
                    .unwrap_or(Date::MIN)
                    .at(hour, min, 0, 0),
            )
            .unwrap_or_else(|_| Timestamp::now())
    }

    #[test]
    fn validates_package_attach_and_status_readiness() {
        assert!(matches!(
            assert_can_attach_package(ExamDeliveryMode::Offline, None),
            Err(ref err) if err.status_code() == StatusCode::CONFLICT
        ));
        assert!(matches!(
            assert_can_attach_package(ExamDeliveryMode::Online, Some(Uuid::new_v4())),
            Err(ref err) if err.status_code() == StatusCode::CONFLICT
        ));
        assert!(assert_can_attach_package(ExamDeliveryMode::Online, None).is_ok());

        assert!(matches!(
            assert_package_status_ready(None),
            Err(ref err) if err.status_code() == StatusCode::NOT_FOUND
        ));
        assert!(matches!(
            assert_package_status_ready(Some(ExamPackageStatus::Draft)),
            Err(AppError::Unprocessable(_))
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
            Err(AppError::Unprocessable(_))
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
        let tz = jakarta_tz();
        let range = parse_jakarta_day_range("2026-11-10", &tz);
        assert_eq!(
            range.ok(),
            Some((ts(2026, 11, 9, 17, 0), ts(2026, 11, 10, 17, 0)))
        );
        assert!(parse_jakarta_day_range("2028-02-29", &tz).is_ok());
        for bad in [
            "2026-02-29",
            "2026-02-31",
            "2026-13-45",
            "garbage",
            "2026-1-1",
        ] {
            assert_eq!(
                parse_jakarta_day_range(bad, &tz)
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
    }
}
