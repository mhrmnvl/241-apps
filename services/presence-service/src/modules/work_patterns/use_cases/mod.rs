pub(super) mod assignments;
pub(super) mod holidays;
pub(super) mod patterns;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{ExpansionContext, ResolvedPattern, count_working_days_for_month};
use super::repo;
use crate::shared::date::month_bounds;
use crate::state::PresenceState;

pub(super) async fn resolve_for_user_and_date(
    pool: &PgPool,
    user_id: Uuid,
    date: Date,
) -> Result<ResolvedPattern, AppError> {
    repo::resolve_pattern_for_user_and_date(pool, user_id, date).await
}

pub(super) async fn is_non_working_day(
    state: &PresenceState,
    date: Date,
) -> Result<bool, AppError> {
    holidays::is_non_working_day(state, date).await
}

pub(super) async fn load_expansion_context(
    state: &PresenceState,
    user_id: Uuid,
    start: Date,
    end: Date,
) -> Result<ExpansionContext, AppError> {
    let pool = &state.pool;
    let assignments =
        repo::assignments::list_overlapping_windows(pool, user_id, start, end).await?;
    let mut pattern_ids: Vec<Uuid> = assignments.iter().map(|w| w.work_pattern_id).collect();
    pattern_ids.sort_unstable();
    pattern_ids.dedup();
    let (pattern_days, default_pattern_days) =
        repo::load_expansion_patterns_and_days(pool, &pattern_ids).await?;
    let holidays = holidays::dates_in_months(state, start, end).await?;
    Ok(ExpansionContext::new(
        assignments,
        pattern_days,
        default_pattern_days,
        holidays,
    ))
}

pub(super) async fn count_working_days_in_month(
    state: &PresenceState,
    year: i32,
    month: u32,
) -> Result<i32, AppError> {
    let (first, last) = month_bounds(year, month)?;
    let Some(working_weekdays) = repo::load_default_working_weekdays(&state.pool).await? else {
        return Ok(0);
    };
    let holidays = holidays::dates_in_months(state, first, last).await?;
    Ok(count_working_days_for_month(
        first,
        last,
        &working_weekdays,
        &holidays,
    ))
}
