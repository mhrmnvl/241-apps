use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::super::domain::{
    LeaveRequestRow, LeaveRequestStatus, LeaveRequestWithType, LeaveTreatment, LeaveTypeSummary,
    ListLeaveRequestsFilter,
};

#[derive(FromRow)]
struct LeaveRequestJoinDbRow {
    id: Uuid,
    requester_id: Uuid,
    leave_type_id: Uuid,
    start_date: NaiveDate,
    end_date: NaiveDate,
    reason: String,
    document_file_id: Option<Uuid>,
    status: String,
    approver_id: Option<Uuid>,
    decided_at: Option<DateTime<Utc>>,
    decision_reason: Option<String>,
    working_day_count: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    lt_code: String,
    lt_name: String,
    lt_treatment: String,
}

impl TryFrom<LeaveRequestJoinDbRow> for LeaveRequestWithType {
    type Error = AppError;

    fn try_from(row: LeaveRequestJoinDbRow) -> Result<Self, Self::Error> {
        let leave_type = LeaveTypeSummary {
            id: row.leave_type_id,
            code: row.lt_code,
            name: row.lt_name,
            treatment: LeaveTreatment::parse_db(&row.lt_treatment)?,
        };
        let request = LeaveRequestRow {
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
        };
        Ok(Self {
            request,
            leave_type,
        })
    }
}

#[derive(FromRow)]
struct LeaveDayDbRow {
    leave_request_id: Uuid,
    date: NaiveDate,
}

pub(in crate::modules::leave) async fn list_requests(
    pool: &PgPool,
    filter: &ListLeaveRequestsFilter,
) -> Result<Vec<LeaveRequestWithType>, AppError> {
    let year_bounds = filter.year.and_then(|y| {
        Some((
            NaiveDate::from_ymd_opt(y, 1, 1)?,
            NaiveDate::from_ymd_opt(y, 12, 31)?,
        ))
    });
    let rows: Vec<LeaveRequestJoinDbRow> = sqlx::query_as(
        "SELECT lr.id, lr.requester_id, lr.leave_type_id, lr.start_date, lr.end_date, lr.reason, \
                lr.document_file_id, lr.status, lr.approver_id, lr.decided_at, lr.decision_reason, \
                lr.working_day_count, lr.created_at, lr.updated_at, \
                lt.code AS lt_code, lt.name AS lt_name, lt.treatment AS lt_treatment \
         FROM leave_requests lr \
         INNER JOIN leave_types lt ON lt.id = lr.leave_type_id \
         WHERE lr.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR lr.requester_id = $1) \
           AND ($2::text IS NULL OR lr.status = $2) \
           AND ($3::date IS NULL OR (lr.start_date >= $3 AND lr.start_date <= $4)) \
         ORDER BY lr.created_at DESC, lr.id ASC",
    )
    .bind(filter.requester_id)
    .bind(filter.status.map(LeaveRequestStatus::as_str))
    .bind(year_bounds.map(|b| b.0))
    .bind(year_bounds.map(|b| b.1))
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(LeaveRequestWithType::try_from)
        .collect()
}

pub(in crate::modules::leave) async fn find_request_with_type(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<LeaveRequestWithType>, AppError> {
    let row: Option<LeaveRequestJoinDbRow> = sqlx::query_as(
        "SELECT lr.id, lr.requester_id, lr.leave_type_id, lr.start_date, lr.end_date, lr.reason, \
                lr.document_file_id, lr.status, lr.approver_id, lr.decided_at, lr.decision_reason, \
                lr.working_day_count, lr.created_at, lr.updated_at, \
                lt.code AS lt_code, lt.name AS lt_name, lt.treatment AS lt_treatment \
         FROM leave_requests lr \
         INNER JOIN leave_types lt ON lt.id = lr.leave_type_id \
         WHERE lr.id = $1 AND lr.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(LeaveRequestWithType::try_from).transpose()
}

pub(in crate::modules::leave) async fn list_days_for_requests(
    pool: &PgPool,
    request_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<NaiveDate>>, AppError> {
    if request_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<LeaveDayDbRow> = sqlx::query_as(
        "SELECT leave_request_id, date FROM leave_days \
         WHERE leave_request_id = ANY($1) ORDER BY date ASC",
    )
    .bind(request_ids)
    .fetch_all(pool)
    .await?;
    let mut map: HashMap<Uuid, Vec<NaiveDate>> = HashMap::with_capacity(request_ids.len());
    for row in rows {
        map.entry(row.leave_request_id).or_default().push(row.date);
    }
    Ok(map)
}

pub(in crate::modules::leave) async fn find_days_for_request<'e, E>(
    executor: E,
    request_id: Uuid,
) -> Result<Vec<NaiveDate>, AppError>
where
    E: PgExecutor<'e>,
{
    let days: Vec<NaiveDate> = sqlx::query_scalar(
        "SELECT date FROM leave_days WHERE leave_request_id = $1 ORDER BY date ASC",
    )
    .bind(request_id)
    .fetch_all(executor)
    .await?;
    Ok(days)
}

pub(in crate::modules::leave) async fn count_pending_requests(
    pool: &PgPool,
) -> Result<i64, AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leave_requests WHERE status = 'PENDING' AND deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    Ok(total)
}
