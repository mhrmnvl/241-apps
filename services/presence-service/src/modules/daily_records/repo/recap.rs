use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{DailySummaryRow, PresenceDayStatus};

#[derive(FromRow)]
struct SummaryDbRow {
    user_id: Uuid,
    status: String,
    late_minutes: i32,
    early_leave_minutes: i32,
}

#[derive(FromRow)]
pub(in crate::modules::daily_records) struct GateSuggestionDbRow {
    pub user_id: Uuid,
    pub status: String,
    pub check_in_at: Option<jiff_sqlx::Timestamp>,
    pub late_minutes: i32,
}

pub(in crate::modules::daily_records) async fn list_summary_rows_for_users(
    pool: &PgPool,
    user_ids: &[Uuid],
    first: Date,
    last: Date,
) -> Result<Vec<DailySummaryRow>, AppError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SummaryDbRow> = sqlx::query_as(
        "SELECT user_id, status, late_minutes, early_leave_minutes \
         FROM daily_presences \
         WHERE deleted_at IS NULL AND date BETWEEN $1 AND $2 AND user_id = ANY($3)",
    )
    .bind(jiff_sqlx::Date::from(first))
    .bind(jiff_sqlx::Date::from(last))
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(DailySummaryRow {
                user_id: row.user_id,
                status: PresenceDayStatus::parse_db(&row.status)?,
                late_minutes: row.late_minutes,
                early_leave_minutes: row.early_leave_minutes,
            })
        })
        .collect()
}

pub(in crate::modules::daily_records) async fn list_gate_suggestions_by_users(
    pool: &PgPool,
    user_ids: &[Uuid],
    date: Date,
) -> Result<Vec<GateSuggestionDbRow>, AppError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<GateSuggestionDbRow> = sqlx::query_as(
        "SELECT user_id, status, check_in_at, late_minutes \
         FROM daily_presences \
         WHERE deleted_at IS NULL AND date = $1 AND user_id = ANY($2) \
         ORDER BY user_id ASC",
    )
    .bind(jiff_sqlx::Date::from(date))
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
