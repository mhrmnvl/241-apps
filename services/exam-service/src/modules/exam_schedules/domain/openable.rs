use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::{ActivityStatus, ExamDeliveryMode};

use super::enums::{ExamScheduleKind, ExamScheduleStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamLifecycle {
    Upcoming,
    Open,
    Finished,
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
    if now < starts_at {
        return ExamLifecycle::Upcoming;
    }
    if now < ends_at {
        return ExamLifecycle::Open;
    }
    ExamLifecycle::Finished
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
) -> Result<(), ExamError> {
    if schedule.status != ExamScheduleStatus::Scheduled {
        return Err(ExamError::forbidden_code(
            "SCHEDULE_CANCELLED",
            "Jadwal ujian sudah dibatalkan",
        ));
    }
    if schedule.delivery_mode == ExamDeliveryMode::Offline {
        return Err(ExamError::conflict(
            "OFFLINE_NOT_STARTABLE",
            "Ujian offline tidak dikerjakan di aplikasi",
        ));
    }
    if schedule.package_id.is_none() {
        return Err(ExamError::conflict(
            "PACKAGE_MISSING",
            "Paket soal belum dipasang",
        ));
    }
    let status = match schedule.kind {
        ExamScheduleKind::Makeup => ActivityStatus::Active,
        ExamScheduleKind::Regular => activity_status.unwrap_or(ActivityStatus::Active),
    };
    if exam_lifecycle(status, schedule.starts_at, schedule.ends_at, now) == ExamLifecycle::Open {
        return Ok(());
    }
    let ended = status == ActivityStatus::Closed || now >= schedule.ends_at;
    let message = if ended {
        "Waktu ujian sudah berakhir"
    } else {
        "Ujian belum dibuka"
    };
    Err(ExamError::conflict("WINDOW_CLOSED", message))
}

pub fn assert_uses_token(
    delivery_mode: ExamDeliveryMode,
    package_id: Option<Uuid>,
) -> Result<(), ExamError> {
    if delivery_mode == ExamDeliveryMode::Offline {
        return Err(ExamError::conflict(
            "OFFLINE_NO_TOKEN",
            "Ujian ini tidak memakai token",
        ));
    }
    if package_id.is_none() {
        return Err(ExamError::conflict(
            "PACKAGE_MISSING",
            "Paket soal belum dipasang",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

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
            Err(ExamError::ForbiddenCode {
                code: "SCHEDULE_CANCELLED",
                ..
            })
        ));

        let offline = OpenableSchedule {
            delivery_mode: ExamDeliveryMode::Offline,
            package_id: None,
            ..base_openable()
        };
        let err_offline = assert_openable(&offline, Some(ActivityStatus::Closed), after).err();
        assert_eq!(
            err_offline.as_ref().map(ExamError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_offline.as_ref().map(ToString::to_string).as_deref(),
            Some("Ujian offline tidak dikerjakan di aplikasi")
        );

        let no_pkg = OpenableSchedule {
            package_id: None,
            ..base_openable()
        };
        let err_pkg = assert_openable(&no_pkg, Some(ActivityStatus::Scheduled), before).err();
        assert_eq!(
            err_pkg.as_ref().map(ExamError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_pkg.as_ref().map(ToString::to_string).as_deref(),
            Some("Paket soal belum dipasang")
        );
    }

    #[test]
    fn assert_openable_refuses_closed_or_outside_windows() {
        let before = ts(2026, 11, 27, 1, 59, 59);
        let inside = ts(2026, 11, 27, 3, 0, 0);
        let after = ts(2026, 11, 27, 4, 0, 0);

        for status in [ActivityStatus::Draft, ActivityStatus::Scheduled] {
            let err = assert_openable(&base_openable(), Some(status), inside).err();
            assert_eq!(
                err.as_ref().map(ToString::to_string).as_deref(),
                Some("Ujian belum dibuka")
            );
        }
        let err_closed =
            assert_openable(&base_openable(), Some(ActivityStatus::Closed), inside).err();
        assert_eq!(
            err_closed.as_ref().map(ToString::to_string).as_deref(),
            Some("Waktu ujian sudah berakhir")
        );
        let err_before =
            assert_openable(&base_openable(), Some(ActivityStatus::Active), before).err();
        assert_eq!(
            err_before.as_ref().map(ToString::to_string).as_deref(),
            Some("Ujian belum dibuka")
        );
        let err_after =
            assert_openable(&base_openable(), Some(ActivityStatus::Active), after).err();
        assert_eq!(
            err_after.as_ref().map(ToString::to_string).as_deref(),
            Some("Waktu ujian sudah berakhir")
        );
    }

    #[test]
    fn assert_uses_token_rejects_offline_and_missing_package() {
        assert!(assert_uses_token(ExamDeliveryMode::Online, Some(Uuid::from_u128(1))).is_ok());

        let err_offline = assert_uses_token(ExamDeliveryMode::Offline, None).err();
        assert_eq!(
            err_offline.as_ref().map(ExamError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_offline.as_ref().map(ToString::to_string).as_deref(),
            Some("Ujian ini tidak memakai token")
        );

        let err_pkg = assert_uses_token(ExamDeliveryMode::Online, None).err();
        assert_eq!(
            err_pkg.as_ref().map(ExamError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert_eq!(
            err_pkg.as_ref().map(ToString::to_string).as_deref(),
            Some("Paket soal belum dipasang")
        );
    }
}
