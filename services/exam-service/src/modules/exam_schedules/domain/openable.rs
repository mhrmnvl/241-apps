use jiff::Timestamp;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::{ActivityStatus, ExamDeliveryMode};

use super::enums::{ExamScheduleKind, ExamScheduleStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamLifecycle {
    Upcoming,
    Open,
    Finished,
}

impl ExamLifecycle {
    #[must_use]
    pub fn at(now: Timestamp, starts_at: Timestamp, ends_at: Timestamp) -> Self {
        if now < starts_at {
            Self::Upcoming
        } else if now < ends_at {
            Self::Open
        } else {
            Self::Finished
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OpenableSchedule {
    pub status: ExamScheduleStatus,
    pub delivery_mode: ExamDeliveryMode,
    pub package_id: Option<Uuid>,
    pub kind: ExamScheduleKind,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
}

pub fn exam_lifecycle(
    activity_status: ActivityStatus,
    starts_at: Timestamp,
    ends_at: Timestamp,
    now: Timestamp,
) -> ExamLifecycle {
    if activity_status != ActivityStatus::Active {
        return ExamLifecycle::Finished;
    }
    ExamLifecycle::at(now, starts_at, ends_at)
}

pub const fn lifecycle_window(
    schedule_kind: ExamScheduleKind,
    schedule_window: (Timestamp, Timestamp),
    activity_window: Option<(Timestamp, Timestamp)>,
) -> (Timestamp, Timestamp) {
    match (schedule_kind, activity_window) {
        (ExamScheduleKind::Regular, Some(window)) => window,
        _ => schedule_window,
    }
}

pub fn schedule_lifecycle(
    schedule: &OpenableSchedule,
    activity_status: Option<ActivityStatus>,
    activity_window: Option<(Timestamp, Timestamp)>,
    now: Timestamp,
) -> ExamLifecycle {
    let status = match schedule.kind {
        ExamScheduleKind::Makeup => ActivityStatus::Active,
        ExamScheduleKind::Regular => activity_status.unwrap_or(ActivityStatus::Active),
    };
    let (starts_at, ends_at) = lifecycle_window(
        schedule.kind,
        (schedule.starts_at, schedule.ends_at),
        activity_window,
    );
    if schedule.delivery_mode == ExamDeliveryMode::Offline {
        return if status != ActivityStatus::Closed && now < starts_at {
            ExamLifecycle::Upcoming
        } else {
            ExamLifecycle::Finished
        };
    }
    if status == ActivityStatus::Scheduled
        || (status == ActivityStatus::Active && schedule.package_id.is_none())
    {
        return if now < ends_at {
            ExamLifecycle::Upcoming
        } else {
            ExamLifecycle::Finished
        };
    }
    exam_lifecycle(status, starts_at, ends_at, now)
}

pub fn assert_openable(
    schedule: &OpenableSchedule,
    activity_status: Option<ActivityStatus>,
    now: Timestamp,
) -> Result<(), AppError> {
    if schedule.status != ExamScheduleStatus::Scheduled {
        return Err(AppError::conflict("SCHEDULE_CANCELLED"));
    }
    if schedule.delivery_mode == ExamDeliveryMode::Offline {
        return Err(AppError::conflict("OFFLINE_NOT_STARTABLE"));
    }
    if schedule.package_id.is_none() {
        return Err(AppError::conflict("PACKAGE_MISSING"));
    }
    let status = match schedule.kind {
        ExamScheduleKind::Makeup => ActivityStatus::Active,
        ExamScheduleKind::Regular => activity_status.unwrap_or(ActivityStatus::Active),
    };
    if exam_lifecycle(status, schedule.starts_at, schedule.ends_at, now) == ExamLifecycle::Open {
        return Ok(());
    }
    let ended = status == ActivityStatus::Closed || now >= schedule.ends_at;
    let window_state = if ended { "ENDED" } else { "NOT_OPEN" };
    Err(AppError::conflict("WINDOW_CLOSED").with("windowState", window_state))
}

pub fn assert_uses_token(
    delivery_mode: ExamDeliveryMode,
    package_id: Option<Uuid>,
) -> Result<(), AppError> {
    if delivery_mode == ExamDeliveryMode::Offline {
        return Err(AppError::conflict("OFFLINE_NO_TOKEN"));
    }
    if package_id.is_none() {
        return Err(AppError::conflict("PACKAGE_MISSING"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::{Value, json};

    use super::*;

    fn ts(year: i16, month: i8, day: i8, hour: i8, min: i8, sec: i8) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(
                jiff::civil::Date::new(year, month, day)
                    .unwrap_or(jiff::civil::Date::MIN)
                    .at(hour, min, sec, 0),
            )
            .unwrap_or_else(|_| Timestamp::now())
    }

    fn base_openable() -> OpenableSchedule {
        OpenableSchedule {
            status: ExamScheduleStatus::Scheduled,
            delivery_mode: ExamDeliveryMode::Online,
            package_id: Some(Uuid::from_u128(1)),
            kind: ExamScheduleKind::Regular,
            starts_at: ts(2026, 11, 27, 2, 0, 0),
            ends_at: ts(2026, 11, 27, 4, 0, 0),
        }
    }

    #[test]
    fn assert_openable_allows_active_regular_legacy_and_makeup_windows() {
        let inside = ts(2026, 11, 27, 3, 0, 0);
        let sched = base_openable();
        assert!(assert_openable(&sched, Some(ActivityStatus::Active), inside).is_ok());
        assert!(assert_openable(&sched, None, inside).is_ok());
        let makeup = OpenableSchedule {
            kind: ExamScheduleKind::Makeup,
            ..sched
        };
        assert!(assert_openable(&makeup, Some(ActivityStatus::Closed), inside).is_ok());
    }

    #[test]
    fn an_exam_is_open_from_its_first_moment_until_its_end() {
        let start = ts(2026, 11, 27, 2, 0, 0);
        let end = ts(2026, 11, 27, 3, 30, 0);
        for (now, expected) in [
            (ts(2026, 11, 27, 1, 59, 59), ExamLifecycle::Upcoming),
            (start, ExamLifecycle::Open),
            (ts(2026, 11, 27, 3, 29, 59), ExamLifecycle::Open),
            (end, ExamLifecycle::Finished),
        ] {
            assert_eq!(ExamLifecycle::at(now, start, end), expected);
        }
    }

    #[test]
    fn assert_openable_refuses_cancelled_offline_and_missing_package() {
        let before = ts(2026, 11, 27, 1, 59, 59);
        let inside = ts(2026, 11, 27, 3, 0, 0);
        let after = ts(2026, 11, 27, 4, 0, 0);

        let cancelled = OpenableSchedule {
            status: ExamScheduleStatus::Cancelled,
            ..base_openable()
        };
        assert!(matches!(
            assert_openable(&cancelled, Some(ActivityStatus::Active), inside),
            Err(AppError::Conflict(refusal)) if refusal.code == "SCHEDULE_CANCELLED"
        ));

        let offline = OpenableSchedule {
            delivery_mode: ExamDeliveryMode::Offline,
            package_id: None,
            ..base_openable()
        };
        let err_offline = assert_openable(&offline, Some(ActivityStatus::Closed), after).err();
        assert_eq!(
            err_offline.as_ref().map(AppError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_offline.map(|e| e.into_refusal().code).as_deref(),
            Some("OFFLINE_NOT_STARTABLE")
        );

        let no_pkg = OpenableSchedule {
            package_id: None,
            ..base_openable()
        };
        let err_pkg = assert_openable(&no_pkg, Some(ActivityStatus::Scheduled), before).err();
        assert_eq!(
            err_pkg.as_ref().map(AppError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_pkg.map(|e| e.into_refusal().code).as_deref(),
            Some("PACKAGE_MISSING")
        );
    }

    fn window_state(err: Option<AppError>) -> Option<Value> {
        let mut refusal = err?.into_refusal();
        assert_eq!(refusal.code, "WINDOW_CLOSED");
        refusal.data.remove("windowState")
    }

    #[test]
    fn assert_openable_refuses_closed_or_outside_windows() {
        let before = ts(2026, 11, 27, 1, 59, 59);
        let inside = ts(2026, 11, 27, 3, 0, 0);
        let after = ts(2026, 11, 27, 4, 0, 0);

        for status in [ActivityStatus::Draft, ActivityStatus::Scheduled] {
            let err = assert_openable(&base_openable(), Some(status), inside).err();
            assert_eq!(window_state(err), Some(json!("NOT_OPEN")));
        }
        let err_closed =
            assert_openable(&base_openable(), Some(ActivityStatus::Closed), inside).err();
        assert_eq!(window_state(err_closed), Some(json!("ENDED")));
        let err_before =
            assert_openable(&base_openable(), Some(ActivityStatus::Active), before).err();
        assert_eq!(window_state(err_before), Some(json!("NOT_OPEN")));
        let err_after =
            assert_openable(&base_openable(), Some(ActivityStatus::Active), after).err();
        assert_eq!(window_state(err_after), Some(json!("ENDED")));
    }

    #[test]
    fn assert_uses_token_rejects_offline_and_missing_package() {
        assert!(assert_uses_token(ExamDeliveryMode::Online, Some(Uuid::from_u128(1))).is_ok());

        let err_offline = assert_uses_token(ExamDeliveryMode::Offline, None).err();
        assert_eq!(
            err_offline.as_ref().map(AppError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_offline.map(|e| e.into_refusal().code).as_deref(),
            Some("OFFLINE_NO_TOKEN")
        );

        let err_pkg = assert_uses_token(ExamDeliveryMode::Online, None).err();
        assert_eq!(
            err_pkg.as_ref().map(AppError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_pkg.map(|e| e.into_refusal().code).as_deref(),
            Some("PACKAGE_MISSING")
        );
    }
}
