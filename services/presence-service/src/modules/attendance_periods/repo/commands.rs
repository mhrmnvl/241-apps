use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};

use super::super::domain::{AttendancePeriodDto, AttendancePeriodStatus};
use super::queries::query_incomplete;
use super::{
    AttendancePeriodRow, ClosePeriodParams, CloseTxOutcome, PERIOD_ADVISORY_LOCK_NS, PERIOD_COLUMNS,
};

pub(in crate::modules::attendance_periods) async fn close_period_tx(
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
        "INSERT INTO attendance_periods (year, month, status, closed_at, closed_by_id, working_days) \
         VALUES ($1, $2, 'CLOSED', $3, $4, $5) \
         ON CONFLICT (year, month) DO UPDATE \
         SET status = 'CLOSED', closed_at = EXCLUDED.closed_at, \
             closed_by_id = EXCLUDED.closed_by_id, \
             working_days = EXCLUDED.working_days, updated_at = now() \
         RETURNING {PERIOD_COLUMNS}"
    );
    let row: AttendancePeriodRow = sqlx::query_as(sqlx::AssertSqlSafe(upsert_sql))
        .bind(params.year)
        .bind(params.month)
        .bind(jiff_sqlx::Timestamp::from(params.closed_at))
        .bind(params.actor_id)
        .bind(params.working_days)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(CloseTxOutcome::Closed(AttendancePeriodDto::try_from(row)?))
}

pub(in crate::modules::attendance_periods) async fn lock_periods_shared_and_check_closed_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    months: &[(i32, i32)],
) -> Result<bool, AppError> {
    if months.is_empty() {
        return Ok(false);
    }
    let mut unique = months.to_vec();
    unique.sort_unstable();
    unique.dedup();
    let mut years = Vec::with_capacity(unique.len());
    let mut month_nums = Vec::with_capacity(unique.len());
    for &(year, month) in &unique {
        let period_key = year * 100 + month;
        sqlx::query("SELECT pg_advisory_xact_lock_shared($1::int4, $2::int4)")
            .bind(PERIOD_ADVISORY_LOCK_NS)
            .bind(period_key)
            .execute(&mut **tx)
            .await?;
        years.push(year);
        month_nums.push(month);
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
