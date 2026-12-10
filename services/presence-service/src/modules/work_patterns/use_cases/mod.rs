pub(super) mod assignments;
pub(super) mod holidays;
pub(super) mod patterns;

use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{ExpansionContext, ResolvedPattern, count_working_days_for_month};
use super::repo;
use crate::shared::date::month_bounds;

pub(super) async fn resolve_for_user_and_date(
    pool: &PgPool,
    user_id: Uuid,
    date: NaiveDate,
) -> Result<ResolvedPattern, AppError> {
    repo::resolve_pattern_for_user_and_date(pool, user_id, date).await
}

pub(super) async fn is_non_working_day(pool: &PgPool, date: NaiveDate) -> Result<bool, AppError> {
    repo::holidays::is_non_working_day(pool, date).await
}

pub(super) async fn load_expansion_context(
    pool: &PgPool,
    user_id: Uuid,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<ExpansionContext, AppError> {
    let assignments =
        repo::assignments::list_overlapping_windows(pool, user_id, start, end).await?;
    let mut pattern_ids: Vec<Uuid> = assignments.iter().map(|w| w.work_pattern_id).collect();
    pattern_ids.sort_unstable();
    pattern_ids.dedup();
    let (pattern_days, default_pattern_days) =
        repo::load_expansion_patterns_and_days(pool, &pattern_ids).await?;
    let holidays = repo::holidays::list_holiday_dates_in_range(pool, start, end).await?;
    Ok(ExpansionContext::new(
        assignments,
        pattern_days,
        default_pattern_days,
        holidays,
    ))
}

pub(super) async fn count_working_days_in_month(
    pool: &PgPool,
    year: i32,
    month: u32,
) -> Result<i32, AppError> {
    let (first, last) = month_bounds(year, month)?;
    let Some(working_weekdays) = repo::load_default_working_weekdays(pool).await? else {
        return Ok(0);
    };
    let holidays = repo::holidays::list_holiday_dates_in_range(pool, first, last).await?;
    Ok(count_working_days_for_month(
        first,
        last,
        &working_weekdays,
        &holidays,
    ))
}
