use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use super::domain::{
    AttendancePeriodDto, AttendancePeriodStatus, IncompleteRecord, deduplicate_months,
};

const PERIOD_COLUMNS: &str =
    "id, year, month, status, closed_at, closed_by, created_at, updated_at";
const PERIOD_ADVISORY_LOCK_NS: i32 = 7_465_001;

#[derive(FromRow)]
struct AttendancePeriodRow {
    id: Uuid,
    year: i32,
    month: i32,
    status: String,
    closed_at: Option<DateTime<Utc>>,
    closed_by: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<AttendancePeriodRow> for AttendancePeriodDto {
    type Error = AppError;

    fn try_from(row: AttendancePeriodRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            year: row.year,
            month: row.month,
            status: AttendancePeriodStatus::parse_db(&row.status)?,
            closed_at: row.closed_at,
            closed_by: row.closed_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(FromRow)]
struct IncompleteRow {
    user_id: Uuid,
    date: NaiveDate,
    total_count: i64,
}

pub(super) struct IncompletePage {
    pub sample: Vec<IncompleteRecord>,
    pub total: i64,
}

pub(super) struct ClosePeriodParams {
    pub year: i32,
    pub month: i32,
    pub first: NaiveDate,
    pub last: NaiveDate,
    pub actor_id: Uuid,
    pub closed_at: DateTime<Utc>,
}

pub(super) enum CloseTxOutcome {
    Closed(AttendancePeriodDto),
    AlreadyClosed,
    Incomplete(IncompletePage),
}

pub(super) async fn list_periods(
    pool: &PgPool,
    year: Option<i32>,
) -> Result<Vec<AttendancePeriodDto>, AppError> {
    let sql = format!(
        "SELECT {PERIOD_COLUMNS} FROM attendance_periods \
         WHERE ($1::int4 IS NULL OR year = $1) \
         ORDER BY year DESC, month DESC, id ASC"
    );
    let rows: Vec<AttendancePeriodRow> = sqlx::query_as(&sql).bind(year).fetch_all(pool).await?;
    rows.into_iter()
        .map(AttendancePeriodDto::try_from)
        .collect()
}

pub(super) async fn find_status(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<AttendancePeriodStatus, AppError> {
    let raw: Option<String> =
        sqlx::query_scalar("SELECT status FROM attendance_periods WHERE year = $1 AND month = $2")
            .bind(year)
            .bind(month)
            .fetch_optional(pool)
            .await?;
    match raw {
        Some(val) => AttendancePeriodStatus::parse_db(&val),
        None => Ok(AttendancePeriodStatus::Open),
    }
}

pub(super) async fn any_period_closed(
    pool: &PgPool,
    months: &[(i32, i32)],
) -> Result<bool, AppError> {
    if months.is_empty() {
        return Ok(false);
    }
    let (years, month_nums) = deduplicate_months(months);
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
    .fetch_one(pool)
    .await?;
    Ok(closed)
}

async fn query_incomplete<'e, E>(
    executor: E,
    first: NaiveDate,
    last: NaiveDate,
) -> Result<IncompletePage, AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<IncompleteRow> = sqlx::query_as(
        "SELECT user_id, date, COUNT(*) OVER() AS total_count \
         FROM daily_presences \
         WHERE deleted_at IS NULL \
           AND date BETWEEN $1 AND $2 \
           AND check_in_at IS NOT NULL \
           AND check_out_at IS NULL \
           AND status IN ('PRESENT', 'LATE') \
         ORDER BY date ASC, id ASC \
         LIMIT 10",
    )
    .bind(first)
    .bind(last)
    .fetch_all(executor)
    .await?;
    let total = rows.first().map_or(0, |row| row.total_count);
    let sample = rows
        .into_iter()
        .map(|row| IncompleteRecord {
            user_id: row.user_id,
            date: row.date,
        })
        .collect();
    Ok(IncompletePage { sample, total })
}

pub(super) async fn find_incomplete(
    pool: &PgPool,
    first: NaiveDate,
    last: NaiveDate,
) -> Result<IncompletePage, AppError> {
    query_incomplete(pool, first, last).await
}

pub(super) async fn close_period_tx(
    pool: &PgPool,
    params: ClosePeriodParams,
) -> Result<CloseTxOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let period_key = params.year * 100 + params.month;
    sqlx::query("SELECT pg_advisory_xact_lock($1::int4, $2::int4)")
        .bind(PERIOD_ADVISORY_LOCK_NS)
        .bind(period_key)
        .execute(&mut *tx)
        .await?;

    let existing: Option<String> =
        sqlx::query_scalar("SELECT status FROM attendance_periods WHERE year = $1 AND month = $2")
            .bind(params.year)
            .bind(params.month)
            .fetch_optional(&mut *tx)
            .await?;
    if existing.as_deref() == Some(AttendancePeriodStatus::Closed.as_str()) {
        return Ok(CloseTxOutcome::AlreadyClosed);
    }

    let incomplete = query_incomplete(&mut *tx, params.first, params.last).await?;
    if !incomplete.sample.is_empty() {
        return Ok(CloseTxOutcome::Incomplete(incomplete));
    }

    let upsert_sql = format!(
        "INSERT INTO attendance_periods (year, month, status, closed_at, closed_by) \
         VALUES ($1, $2, 'CLOSED', $3, $4) \
         ON CONFLICT (year, month) DO UPDATE \
         SET status = 'CLOSED', closed_at = EXCLUDED.closed_at, \
             closed_by = EXCLUDED.closed_by, updated_at = now() \
         RETURNING {PERIOD_COLUMNS}"
    );
    let row: AttendancePeriodRow = sqlx::query_as(&upsert_sql)
        .bind(params.year)
        .bind(params.month)
        .bind(params.closed_at)
        .bind(params.actor_id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(CloseTxOutcome::Closed(AttendancePeriodDto::try_from(row)?))
}
