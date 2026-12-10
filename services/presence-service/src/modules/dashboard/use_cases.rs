use chrono::Datelike;
use platform_core::error::AppError;
use platform_core::time::jakarta_date;
use uuid::Uuid;

use super::domain::{
    AttendanceTodayDto, MyLeaveBalanceItemDto, MyPresenceDashboardDto, MyTodayPresenceDto,
    PendingLeavesDto, compute_attendance_today,
};
use super::repo;
use crate::modules::credentials::PresenceSubjectType;
use crate::modules::{credentials, daily_records, leave};
use crate::state::PresenceState;

pub(super) async fn attendance_today(
    state: &PresenceState,
) -> Result<AttendanceTodayDto, AppError> {
    let today = jakarta_date(state.clock.now(), state.tz);
    let counts = repo::count_employee_statuses_for_date(&state.pool, today).await?;
    let holders =
        credentials::count_active_holders(&state.pool, PresenceSubjectType::Employee).await?;
    Ok(compute_attendance_today(today, counts, holders))
}

pub(super) async fn pending_leaves(state: &PresenceState) -> Result<PendingLeavesDto, AppError> {
    let total = leave::count_pending_requests(&state.pool).await?;
    Ok(PendingLeavesDto { total })
}

pub(super) async fn my_dashboard(
    state: &PresenceState,
    user_id: Uuid,
    can_read_leaves: bool,
) -> Result<MyPresenceDashboardDto, AppError> {
    let today_date = jakarta_date(state.clock.now(), state.tz);
    let today = daily_records::find_by_user_and_date(&state.pool, user_id, today_date)
        .await?
        .map(|row| MyTodayPresenceDto {
            status: row.status,
            clock_in: row.check_in_at,
            clock_out: row.check_out_at,
        });
    let leave_balance = if can_read_leaves {
        leave::find_balances_for_user(&state.pool, user_id, today_date.year())
            .await?
            .into_iter()
            .map(|row| MyLeaveBalanceItemDto {
                leave_type_name: row.name,
                remaining_days: i64::from(row.remaining),
            })
            .collect()
    } else {
        Vec::new()
    };
    Ok(MyPresenceDashboardDto {
        today,
        leave_balance,
    })
}
