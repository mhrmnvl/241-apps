use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

pub const FUTURE_SCAN_TOLERANCE_SECONDS: i64 = 30;
pub const MAX_OFFLINE_WINDOW_HOURS: i64 = 8;
const MAX_OFFLINE_WINDOW_HOURS_I32: i32 = 8;

pub trait ClockPort: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl ClockPort for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClockAnchor {
    pub server_time: DateTime<Utc>,
    pub anchor_id: Uuid,
    pub max_offline_window_hours: i32,
}

impl ClockAnchor {
    pub fn new(server_time: DateTime<Utc>) -> Self {
        Self {
            server_time,
            anchor_id: Uuid::new_v4(),
            max_offline_window_hours: MAX_OFFLINE_WINDOW_HOURS_I32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanTimeVerdict {
    Accepted(DateTime<Utc>),
    Rejected { reason: String },
}

pub fn resolve_occurred_at(now: DateTime<Utc>, claimed: Option<DateTime<Utc>>) -> ScanTimeVerdict {
    let Some(ts) = claimed else {
        return ScanTimeVerdict::Accepted(now);
    };
    let future_limit = now + TimeDelta::seconds(FUTURE_SCAN_TOLERANCE_SECONDS);
    if ts > future_limit {
        return ScanTimeVerdict::Rejected {
            reason: "Waktu pemindaian melebihi batas toleransi waktu server".to_owned(),
        };
    }
    let oldest_allowed = now - TimeDelta::hours(MAX_OFFLINE_WINDOW_HOURS);
    if ts < oldest_allowed {
        return ScanTimeVerdict::Rejected {
            reason: "Waktu pemindaian offline kedaluwarsa (melebihi batas 8 jam)".to_owned(),
        };
    }
    ScanTimeVerdict::Accepted(ts)
}
