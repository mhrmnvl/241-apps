use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    MonthlyPresenceSummaryDto, PresenceDayStatus, deduplicate_preserve_order, summarize_daily_rows,
};
use super::super::repo;
use crate::shared::date::parse_flexible_date;

const MAX_INTERNAL_USER_IDS: usize = 1000;

pub(crate) struct GateSuggestionOutput {
    pub user_id: Uuid,
    pub status: PresenceDayStatus,
    pub check_in_at: Option<Timestamp>,
    pub late_minutes: i32,
}

fn validate_user_id_limit(user_ids: &[Uuid]) -> Result<(), AppError> {
    if user_ids.len() > MAX_INTERNAL_USER_IDS {
        return Err(AppError::bad_request_code(
            "TOO_MANY_USER_IDS",
            format!("Maksimal {MAX_INTERNAL_USER_IDS} userIds per permintaan"),
        ));
    }
    Ok(())
}

pub(crate) async fn by_users(
    pool: &PgPool,
    user_ids: Vec<Uuid>,
    raw_date: &str,
) -> Result<Vec<GateSuggestionOutput>, AppError> {
    let date = parse_flexible_date(raw_date)?;
    validate_user_id_limit(&user_ids)?;
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let deduped = deduplicate_preserve_order(&user_ids);
    let rows = repo::recap::list_gate_suggestions_by_users(pool, &deduped, date).await?;
    rows.into_iter()
        .map(|row| {
            Ok(GateSuggestionOutput {
                user_id: row.user_id,
                status: PresenceDayStatus::parse_db(&row.status)?,
                check_in_at: row.check_in_at.map(jiff_sqlx::Timestamp::to_jiff),
                late_minutes: row.late_minutes,
            })
        })
        .collect()
}

pub(crate) async fn monthly_summary(
    pool: &PgPool,
    user_ids: Vec<Uuid>,
    year: i32,
    month: i32,
) -> Result<Vec<MonthlyPresenceSummaryDto>, AppError> {
    let (first, last, _) = super::parse_period_bounds(year, month)?;
    validate_user_id_limit(&user_ids)?;
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let deduped = deduplicate_preserve_order(&user_ids);
    let rows = repo::recap::list_summary_rows_for_users(pool, &deduped, first, last).await?;
    let totals = summarize_daily_rows(&deduped, &rows);
    Ok(totals
        .into_iter()
        .map(MonthlyPresenceSummaryDto::from)
        .collect())
}
