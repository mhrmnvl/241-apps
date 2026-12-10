use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::shared::policy::ExamType;

use super::ExamSchedule;

pub const MAX_DURATION_MINUTES: i32 = 24 * 60;
pub const MAX_WINDOW_DAYS: i64 = 14;
pub const CANCELLED_MESSAGE: &str = "Jadwal sudah dibatalkan";
pub const EXTEND_ONLY_MESSAGE: &str =
    "Jadwal sudah punya sesi: hanya waktu selesai yang bisa diperpanjang";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduleWindow {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub duration_minutes: i32,
}

const MS_PER_MINUTE: i64 = 60_000;
const MS_PER_DAY: i64 = 86_400_000;

pub fn validate_schedule_window(window: ScheduleWindow) -> Result<(), ExamError> {
    let span_ms = window
        .ends_at
        .timestamp_millis()
        .saturating_sub(window.starts_at.timestamp_millis());
    if span_ms <= 0 {
        return Err(ExamError::bad_request(
            "Waktu selesai harus setelah waktu mulai",
        ));
    }
    if window.duration_minutes < 1 {
        return Err(ExamError::bad_request("Durasi minimal 1 menit"));
    }
    if window.duration_minutes > MAX_DURATION_MINUTES {
        return Err(ExamError::bad_request("Durasi maksimal 24 jam"));
    }
    if span_ms > MAX_WINDOW_DAYS * MS_PER_DAY {
        return Err(ExamError::bad_request("Jendela ujian maksimal 14 hari"));
    }
    if i64::from(window.duration_minutes) * MS_PER_MINUTE > span_ms {
        return Err(ExamError::bad_request(
            "Durasi tidak boleh lebih panjang dari jendela ujian",
        ));
    }
    Ok(())
}

pub fn assert_window_not_past(ends_at: DateTime<Utc>, now: DateTime<Utc>) -> Result<(), ExamError> {
    if ends_at <= now {
        return Err(ExamError::bad_request("Jendela ujian sudah lewat"));
    }
    Ok(())
}

pub fn validate_min_submit_minutes(min_submit_minutes: Option<i32>) -> Result<(), ExamError> {
    if let Some(minutes) = min_submit_minutes
        && !(0..=MAX_DURATION_MINUTES).contains(&minutes)
    {
        return Err(ExamError::bad_request(
            "Minimal waktu kumpul harus 0 sampai 1440 menit",
        ));
    }
    Ok(())
}

pub fn assert_post_session_patch_allowed(
    existing: &ExamSchedule,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    duration_minutes: i32,
    exam_type: ExamType,
    event_id: Option<Uuid>,
) -> Result<(), ExamError> {
    let unchanged = starts_at == existing.starts_at
        && duration_minutes == existing.duration_minutes
        && exam_type == existing.exam_type
        && event_id == existing.event_id
        && ends_at >= existing.ends_at;
    if !unchanged {
        return Err(ExamError::conflict(
            "SCHEDULE_HAS_SESSIONS",
            EXTEND_ONLY_MESSAGE,
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::{Duration, TimeZone};

    use crate::modules::exam_activities::ExamDeliveryMode;
    use crate::modules::exam_schedules::domain::{ExamScheduleKind, ExamScheduleStatus};

    use super::*;

    fn ts(year: i32, month: u32, day: u32, hour: u32, min: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, min, 0)
            .single()
            .unwrap_or_else(Utc::now)
    }

    fn base_schedule() -> ExamSchedule {
        let start = ts(2026, 11, 2, 1, 0);
        let end = ts(2026, 11, 2, 4, 0);
        ExamSchedule {
            id: Uuid::from_u128(1),
            delivery_mode: ExamDeliveryMode::Online,
            package_id: Some(Uuid::from_u128(2)),
            package_title: Some("PH".to_owned()),
            subject_id: Some(Uuid::from_u128(3)),
            classroom_id: Uuid::from_u128(4),
            semester_id: Uuid::from_u128(5),
            event_id: None,
            event_name: None,
            starts_at: start,
            ends_at: end,
            duration_minutes: 90,
            exam_type: ExamType::Daily,
            kind: ExamScheduleKind::Regular,
            makeup_of_id: None,
            token_rotation: 0,
            activity_id: None,
            activity_token_rotation: None,
            activity_token_mode: None,
            activity_policy: None,
            min_submit_minutes: 0,
            status: ExamScheduleStatus::Scheduled,
            created_by_id: Uuid::from_u128(6),
            created_at: start,
            updated_at: start,
        }
    }

    fn win(
        starts_at: DateTime<Utc>,
        ends_at: DateTime<Utc>,
        duration_minutes: i32,
    ) -> ScheduleWindow {
        ScheduleWindow {
            starts_at,
            ends_at,
            duration_minutes,
        }
    }

    #[test]
    fn validate_schedule_window_enforces_bounds_and_duration_fit() {
        let start = ts(2026, 11, 2, 1, 0);
        let end = ts(2026, 11, 2, 4, 0);
        assert!(validate_schedule_window(win(start, end, 90)).is_ok());
        let cases = [
            (
                win(end, start, 90),
                "Waktu selesai harus setelah waktu mulai",
            ),
            (win(start, end, 0), "Durasi minimal 1 menit"),
            (
                win(start, start + Duration::days(2), MAX_DURATION_MINUTES + 1),
                "Durasi maksimal 24 jam",
            ),
            (
                win(
                    start,
                    start + Duration::days(MAX_WINDOW_DAYS) + Duration::seconds(1),
                    90,
                ),
                "Jendela ujian maksimal 14 hari",
            ),
            (
                win(start, end, 181),
                "Durasi tidak boleh lebih panjang dari jendela ujian",
            ),
        ];
        for (window, expected) in cases {
            assert_eq!(
                validate_schedule_window(window)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn validates_not_past_and_min_submit_minutes() {
        let start = ts(2026, 11, 2, 1, 0);
        let end = ts(2026, 11, 2, 4, 0);
        assert_eq!(
            assert_window_not_past(end, end)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("Jendela ujian sudah lewat")
        );
        assert!(assert_window_not_past(end, start).is_ok());
        assert!(validate_min_submit_minutes(None).is_ok());
        assert!(validate_min_submit_minutes(Some(0)).is_ok());
        assert!(validate_min_submit_minutes(Some(1440)).is_ok());
        for bad in [-1, 1441] {
            assert_eq!(
                validate_min_submit_minutes(Some(bad))
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
    }

    #[test]
    fn post_session_patch_allows_only_extending_ends_at() {
        let sched = base_schedule();
        let later = ts(2026, 11, 2, 6, 0);
        let earlier = ts(2026, 11, 2, 3, 0);
        let check = |s, e, d, t, ev| assert_post_session_patch_allowed(&sched, s, e, d, t, ev);

        assert!(check(sched.starts_at, later, 90, ExamType::Daily, None).is_ok());
        assert!(check(sched.starts_at, sched.ends_at, 90, ExamType::Daily, None).is_ok());
        for res in [
            check(
                sched.starts_at + Duration::minutes(1),
                later,
                90,
                ExamType::Daily,
                None,
            ),
            check(sched.starts_at, earlier, 90, ExamType::Daily, None),
            check(sched.starts_at, later, 60, ExamType::Daily, None),
            check(sched.starts_at, later, 90, ExamType::Midterm, None),
            check(
                sched.starts_at,
                later,
                90,
                ExamType::Daily,
                Some(Uuid::from_u128(9)),
            ),
        ] {
            let err = res.err();
            assert_eq!(
                err.as_ref().map(ExamError::status_code),
                Some(StatusCode::CONFLICT)
            );
            assert_eq!(
                err.as_ref().map(ToString::to_string).as_deref(),
                Some(EXTEND_ONLY_MESSAGE)
            );
        }
    }
}
