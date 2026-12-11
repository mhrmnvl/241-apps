use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{LeaveRequestRow, LeaveRequestStatus};

pub(super) const REQUEST_COLUMNS: &str = "id, requester_id, leave_type_id, start_date, end_date, \
     reason, document_file_id, status, approver_id, decided_at, decision_reason, \
     working_day_count, created_at, updated_at";

#[derive(FromRow)]
pub(super) struct LeaveRequestDbRow {
    pub id: Uuid,
    pub requester_id: Uuid,
    pub leave_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub reason: String,
    pub document_file_id: Option<Uuid>,
    pub status: String,
    pub approver_id: Option<Uuid>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decision_reason: Option<String>,
    pub working_day_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<LeaveRequestDbRow> for LeaveRequestRow {
    type Error = AppError;

    fn try_from(row: LeaveRequestDbRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            requester_id: row.requester_id,
            leave_type_id: row.leave_type_id,
            start_date: row.start_date,
            end_date: row.end_date,
            reason: row.reason,
            document_file_id: row.document_file_id,
            status: LeaveRequestStatus::parse_db(&row.status)?,
            approver_id: row.approver_id,
            decided_at: row.decided_at,
            decision_reason: row.decision_reason,
            working_day_count: row.working_day_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

pub(in crate::modules::leave) struct InsertLeaveRequestParams {
    pub requester_id: Uuid,
    pub leave_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub reason: String,
    pub document_file_id: Option<Uuid>,
    pub status: LeaveRequestStatus,
    pub approver_id: Option<Uuid>,
    pub decided_at: Option<DateTime<Utc>>,
    pub working_day_count: i32,
}

pub(in crate::modules::leave) async fn insert_request_with_days_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertLeaveRequestParams,
    days: &[NaiveDate],
) -> Result<LeaveRequestRow, AppError> {
    let sql = format!(
        "INSERT INTO leave_requests \
         (requester_id, leave_type_id, start_date, end_date, reason, document_file_id, \
          status, approver_id, decided_at, working_day_count) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         RETURNING {REQUEST_COLUMNS}"
    );
    let row: LeaveRequestDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(params.requester_id)
        .bind(params.leave_type_id)
        .bind(params.start_date)
        .bind(params.end_date)
        .bind(params.reason)
        .bind(params.document_file_id)
        .bind(params.status.as_str())
        .bind(params.approver_id)
        .bind(params.decided_at)
        .bind(params.working_day_count)
        .fetch_one(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO leave_days (leave_request_id, date) \
         SELECT $1, d FROM UNNEST($2::date[]) AS d",
    )
    .bind(row.id)
    .bind(days)
    .execute(&mut **tx)
    .await?;
    LeaveRequestRow::try_from(row)
}
