use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::daily_records::PresenceDayStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceTodayDto {
    pub present: i64,
    pub late: i64,
    pub on_leave: i64,
    pub not_scanned: i64,
    pub date: Date,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingLeavesDto {
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyTodayPresenceDto {
    pub status: PresenceDayStatus,
    pub clock_in: Option<Timestamp>,
    pub clock_out: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyLeaveBalanceItemDto {
    pub leave_type_name: String,
    pub remaining_days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyPresenceDashboardDto {
    pub today: Option<MyTodayPresenceDto>,
    pub leave_balance: Vec<MyLeaveBalanceItemDto>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct TodayStatusCounts {
    pub present: i64,
    pub late: i64,
    pub on_leave: i64,
    pub not_expected: i64,
}

pub(crate) fn compute_attendance_today(
    date: Date,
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

    fn d(y: i16, m: i8, day: i8) -> Date {
        jiff::civil::date(y, m, day)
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
