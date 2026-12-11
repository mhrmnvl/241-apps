use jiff::Timestamp;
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
    let row: Option<LeaveRequestDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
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
    decided_at: Option<Timestamp>,
    decision_reason: Option<&str>,
) -> Result<LeaveRequestRow, AppError> {
    let sql = format!(
        "UPDATE leave_requests \
         SET status = $2, approver_id = $3, decided_at = $4, decision_reason = $5, \
             updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {REQUEST_COLUMNS}"
    );
    let row: LeaveRequestDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(status.as_str())
        .bind(approver_id)
        .bind((decided_at).map(jiff_sqlx::Timestamp::from))
        .bind(decision_reason)
        .fetch_one(&mut **tx)
        .await?;
    LeaveRequestRow::try_from(row)
}
