use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::daily_records::PresenceDayStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceTodayDto {
    pub present: i64,
    pub late: i64,
    pub on_leave: i64,
    pub not_scanned: i64,
    pub date: NaiveDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PendingLeavesDto {
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyTodayPresenceDto {
    pub status: PresenceDayStatus,
    pub clock_in: Option<DateTime<Utc>>,
    pub clock_out: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyLeaveBalanceItemDto {
    pub leave_type_name: String,
    pub remaining_days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyPresenceDashboardDto {
    pub today: Option<MyTodayPresenceDto>,
    pub leave_balance: Vec<MyLeaveBalanceItemDto>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TodayStatusCounts {
    pub present: i64,
    pub late: i64,
    pub on_leave: i64,
    pub not_expected: i64,
}

pub fn compute_attendance_today(
    date: NaiveDate,
    counts: TodayStatusCounts,
    active_employee_holders: i64,
) -> AttendanceTodayDto {
    let accounted = counts.present + counts.late + counts.on_leave + counts.not_expected;
    let not_scanned = (active_employee_holders - accounted).max(0);
    AttendanceTodayDto {
        present: counts.present,
        late: counts.late,
        on_leave: counts.on_leave,
        not_scanned,
        date,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap_or(NaiveDate::MIN)
    }

    #[test]
    fn computes_not_scanned_and_clamps_at_zero() {
        let dto = compute_attendance_today(
            d(2026, 8, 18),
            TodayStatusCounts {
                present: 10,
                late: 2,
                on_leave: 3,
                not_expected: 1,
            },
            20,
        );
        assert_eq!(dto.not_scanned, 4);

        let clamped = compute_attendance_today(
            d(2026, 8, 18),
            TodayStatusCounts {
                present: 5,
                late: 1,
                on_leave: 0,
                not_expected: 0,
            },
            4,
        );
        assert_eq!(clamped.not_scanned, 0);
    }
}
