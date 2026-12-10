use std::collections::HashSet;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{LeaveRequestRow, LeaveRequestStatus};
use super::mutations::{LeaveRequestDbRow, REQUEST_COLUMNS};

pub(in crate::modules::leave) async fn lock_request_for_update_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<LeaveRequestRow>, AppError> {
    let sql = format!(
        "SELECT {REQUEST_COLUMNS} FROM leave_requests \
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    );
    let row: Option<LeaveRequestDbRow> = sqlx::query_as(&sql)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(LeaveRequestRow::try_from).transpose()
}

pub(in crate::modules::leave) async fn update_decision_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    status: LeaveRequestStatus,
    approver_id: Option<Uuid>,
    decided_at: Option<DateTime<Utc>>,
    decision_reason: Option<&str>,
) -> Result<LeaveRequestRow, AppError> {
    let sql = format!(
        "UPDATE leave_requests \
         SET status = $2, approver_id = $3, decided_at = $4, decision_reason = $5, \
             updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {REQUEST_COLUMNS}"
    );
    let row: LeaveRequestDbRow = sqlx::query_as(&sql)
        .bind(id)
        .bind(status.as_str())
        .bind(approver_id)
        .bind(decided_at)
        .bind(decision_reason)
        .fetch_one(&mut **tx)
        .await?;
    LeaveRequestRow::try_from(row)
}

pub(in crate::modules::leave) async fn any_period_closed_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    months: &[(i32, i32)],
) -> Result<bool, AppError> {
    if months.is_empty() {
        return Ok(false);
    }
    let mut seen = HashSet::with_capacity(months.len());
    let mut years = Vec::with_capacity(months.len());
    let mut month_nums = Vec::with_capacity(months.len());
    for &(year, month) in months {
        if seen.insert((year, month)) {
            years.push(year);
            month_nums.push(month);
        }
    }
    let closed: bool = sqlx::query_scalar(
        "SELECT EXISTS(\
            SELECT 1 FROM attendance_periods ap \
            JOIN UNNEST($1::int4[], $2::int4[]) AS m(year, month) \
              ON ap.year = m.year AND ap.month = m.month \
            WHERE ap.status = 'CLOSED'\
        )",
    )
    .bind(&years)
    .bind(&month_nums)
    .fetch_one(&mut **tx)
    .await?;
    Ok(closed)
}
