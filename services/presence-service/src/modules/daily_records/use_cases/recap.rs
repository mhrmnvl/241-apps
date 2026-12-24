use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    MonthlySummaryTotals, PresenceRecapDto, PresenceRecapRowDto, RecapPeriodDto,
    compute_attendance_rate, summarize_daily_rows,
};
use super::super::repo;
use crate::modules::credentials::PresenceSubjectType;
use crate::modules::{attendance_periods, credentials, work_patterns};
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::PresenceState;

pub(crate) struct RecapFilter {
    pub year: Option<i32>,
    pub month: Option<i32>,
    pub subject_type: Option<PresenceSubjectType>,
    pub user_id: Option<Uuid>,
}

fn build_sorted_recap_rows(
    totals: Vec<MonthlySummaryTotals>,
    profiles: &HashMap<Uuid, ProfileSummary>,
) -> Vec<PresenceRecapRowDto> {
    let mut rows: Vec<PresenceRecapRowDto> = totals
        .into_iter()
        .map(|t| {
            let attendance_rate = compute_attendance_rate(t.present_days, t.absent_days);
            let display_name = profiles.get(&t.user_id).map(|p| p.name.clone());
            PresenceRecapRowDto {
                user_id: t.user_id,
                display_name,
                present_days: t.present_days,
                absent_days: t.absent_days,
                late_count: t.late_count,
                late_minutes: t.late_minutes,
                early_leave_count: t.early_leave_count,
                leave_days: t.leave_days,
                official_duty_days: t.official_duty_days,
                attendance_rate,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        let a_name = a.display_name.as_deref().unwrap_or("");
        let b_name = b.display_name.as_deref().unwrap_or("");
        a_name.cmp(b_name).then_with(|| a.user_id.cmp(&b.user_id))
    });
    rows
}

async fn count_working_days(
    state: &PresenceState,
    year: i32,
    month: i32,
    month_u32: u32,
) -> Result<Option<i32>, AppError> {
    let kept = attendance_periods::find_kept_working_days(&state.pool, year, month).await?;
    if kept.is_some() {
        return Ok(kept);
    }
    match work_patterns::count_working_days_in_month(state, year, month_u32).await {
        Ok(days) => Ok(Some(days)),
        Err(AppError::ServiceUnavailable(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

pub(crate) async fn execute(
    state: &PresenceState,
    filter: RecapFilter,
) -> Result<PresenceRecapDto, AppError> {
    let year = filter
        .year
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "year"))?;
    let month = filter
        .month
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "month"))?;
    let (first, last, month_u32) = super::parse_period_bounds(year, month)?;
    let subject_type = filter.subject_type.unwrap_or(PresenceSubjectType::Employee);
    let roster_ids =
        credentials::list_active_roster_user_ids(&state.pool, subject_type, filter.user_id).await?;
    let period_status = attendance_periods::find_status(&state.pool, year, month).await?;
    let working_days = count_working_days(state, year, month, month_u32).await?;
    let profiles = state.profile_lookup.resolve_profiles(&roster_ids).await?;
    let summary_rows =
        repo::recap::list_summary_rows_for_users(&state.pool, &roster_ids, first, last).await?;
    let totals = summarize_daily_rows(&roster_ids, &summary_rows);
    let rows = build_sorted_recap_rows(totals, &profiles);

    Ok(PresenceRecapDto {
        period: RecapPeriodDto {
            year,
            month,
            status: period_status,
            working_days,
        },
        rows,
    })
}
