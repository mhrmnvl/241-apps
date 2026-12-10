use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::{ExamDeliveryMode, ExamOfflineKind};

use super::ExamSessionStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamRoomActivityRef {
    pub id: Uuid,
    pub event_id: Uuid,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
}

pub const MONITOR_STALE_MS: i64 = 45_000;
pub const MONITOR_MIN_LIMIT: i64 = 5;
pub const MONITOR_MAX_LIMIT: i64 = 100;
pub const MONITOR_DEFAULT_LIMIT: i64 = 25;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MonitorStatus {
    #[default]
    All,
    NotStarted,
    InProgress,
    Locked,
    Submitted,
    Absent,
}

#[derive(Debug, Clone)]
pub struct MonitorSessionRecord {
    pub id: Uuid,
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub status: ExamSessionStatus,
    pub started_at: DateTime<Utc>,
    pub deadline: DateTime<Utc>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub extra_minutes: i32,
    pub synced_answer_count: i32,
    pub unsynced_count: i32,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub last_battery_level: Option<i32>,
    pub is_charging: Option<bool>,
    pub dnd_granted: Option<bool>,
    pub lock_task_active: Option<bool>,
    pub battery_unrestricted: Option<bool>,
    pub kiosk_mode: String,
    pub client: String,
    pub violation_count: i32,
    pub locked_by_violation: bool,
    pub requires_token_reentry: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEventSummary {
    pub session_id: Uuid,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub detail: Option<String>,
}

pub fn clamp_monitor_limit(limit: Option<i64>) -> i64 {
    limit
        .unwrap_or(MONITOR_DEFAULT_LIMIT)
        .clamp(MONITOR_MIN_LIMIT, MONITOR_MAX_LIMIT)
}

pub fn is_offline_or_unsynced(
    status: ExamSessionStatus,
    unsynced_count: i32,
    last_seen_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> bool {
    if status != ExamSessionStatus::InProgress {
        return false;
    }
    if unsynced_count > 0 {
        return true;
    }
    let Some(seen) = last_seen_at else {
        return true;
    };
    (now - seen).num_milliseconds() > MONITOR_STALE_MS
}

pub fn schedule_to_show<'a, T, FS, FE, FStatus>(
    candidates: &'a [T],
    starts_at: FS,
    ends_at: FE,
    session_status_of: FStatus,
    now: DateTime<Utc>,
) -> Option<&'a T>
where
    FS: Fn(&T) -> DateTime<Utc>,
    FE: Fn(&T) -> DateTime<Utc>,
    FStatus: Fn(&T) -> Option<ExamSessionStatus>,
{
    if candidates.is_empty() {
        return None;
    }
    let mut by_start: Vec<&'a T> = candidates.iter().collect();
    by_start.sort_by_key(|row| starts_at(row));
    if let Some(&last_in_progress) = by_start
        .iter()
        .rev()
        .find(|row| session_status_of(row) == Some(ExamSessionStatus::InProgress))
    {
        return Some(last_in_progress);
    }
    if let Some(&last_running) = by_start
        .iter()
        .rev()
        .find(|row| starts_at(row) <= now && now < ends_at(row))
    {
        return Some(last_running);
    }
    if let Some(&first_upcoming) = by_start.iter().find(|row| starts_at(row) > now) {
        return Some(first_upcoming);
    }
    by_start.last().copied()
}

pub fn exam_window_of<T, FS, FE>(
    schedules: &[T],
    starts_at: FS,
    ends_at: FE,
) -> Option<(DateTime<Utc>, DateTime<Utc>)>
where
    FS: Fn(&T) -> DateTime<Utc>,
    FE: Fn(&T) -> DateTime<Utc>,
{
    let first = schedules.first()?;
    let mut min_start = starts_at(first);
    let mut max_end = ends_at(first);
    for row in &schedules[1..] {
        let s = starts_at(row);
        let e = ends_at(row);
        if s < min_start {
            min_start = s;
        }
        if e > max_end {
            max_end = e;
        }
    }
    Some((min_start, max_end))
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, TimeZone};

    use super::*;

    fn ts(hour: u32, min: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 23, hour, min, 0)
            .single()
            .unwrap_or_else(Utc::now)
    }

    #[derive(Debug, PartialEq, Eq)]
    struct StubSched {
        name: &'static str,
        starts_at: DateTime<Utc>,
        ends_at: DateTime<Utc>,
    }

    #[test]
    fn clamps_monitor_limit_within_bounds() {
        assert_eq!(clamp_monitor_limit(None), 25);
        assert_eq!(clamp_monitor_limit(Some(1)), 5);
        assert_eq!(clamp_monitor_limit(Some(50)), 50);
        assert_eq!(clamp_monitor_limit(Some(500)), 100);
    }

    #[test]
    fn detects_offline_or_unsynced_in_progress_sessions() {
        let now = ts(2, 0);
        assert!(!is_offline_or_unsynced(
            ExamSessionStatus::Submitted,
            5,
            None,
            now
        ));
        assert!(is_offline_or_unsynced(
            ExamSessionStatus::InProgress,
            1,
            Some(now),
            now
        ));
        assert!(is_offline_or_unsynced(
            ExamSessionStatus::InProgress,
            0,
            None,
            now
        ));
        assert!(is_offline_or_unsynced(
            ExamSessionStatus::InProgress,
            0,
            Some(now - Duration::milliseconds(45_001)),
            now
        ));
        assert!(!is_offline_or_unsynced(
            ExamSessionStatus::InProgress,
            0,
            Some(now - Duration::milliseconds(45_000)),
            now
        ));
    }

    #[test]
    fn selects_schedule_to_show_and_computes_exam_window() {
        let quran = StubSched {
            name: "quran",
            starts_at: ts(0, 0),
            ends_at: ts(2, 0),
        };
        let indo = StubSched {
            name: "indonesia",
            starts_at: ts(2, 15),
            ends_at: ts(3, 30),
        };
        let list = [quran, indo];

        let running_second = schedule_to_show(
            &list,
            |r| r.starts_at,
            |r| r.ends_at,
            |r| (r.name == "quran").then_some(ExamSessionStatus::Submitted),
            ts(2, 20),
        );
        assert_eq!(running_second.map(|r| r.name), Some("indonesia"));

        let still_working = schedule_to_show(
            &list,
            |r| r.starts_at,
            |r| r.ends_at,
            |r| (r.name == "quran").then_some(ExamSessionStatus::InProgress),
            ts(2, 20),
        );
        assert_eq!(still_working.map(|r| r.name), Some("quran"));

        let between = schedule_to_show(&list, |r| r.starts_at, |r| r.ends_at, |_| None, ts(2, 5));
        assert_eq!(between.map(|r| r.name), Some("indonesia"));

        let after_all = schedule_to_show(&list, |r| r.starts_at, |r| r.ends_at, |_| None, ts(5, 0));
        assert_eq!(after_all.map(|r| r.name), Some("indonesia"));

        let empty: [StubSched; 0] = [];
        assert!(
            schedule_to_show(&empty, |r| r.starts_at, |r| r.ends_at, |_| None, ts(2, 0)).is_none()
        );

        assert_eq!(
            exam_window_of(&list, |r| r.starts_at, |r| r.ends_at),
            Some((ts(0, 0), ts(3, 30)))
        );
        assert_eq!(exam_window_of(&empty, |r| r.starts_at, |r| r.ends_at), None);
    }
}
