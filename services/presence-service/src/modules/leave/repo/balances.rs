use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::LeaveBalanceRow;

const LEAVE_QUOTA_LOCK_NS: i32 = 7_465_003;

#[derive(FromRow)]
struct LeaveBalanceDbRow {
    leave_type_id: Uuid,
    code: String,
    name: String,
    quota: i32,
    used: i32,
}

fn year_bounds(year: i32) -> Result<(Date, Date), AppError> {
    let y = i16::try_from(year)
        .map_err(|_| AppError::bad_request_code("INVALID_YEAR", "Tahun tidak valid"))?;
    let first = Date::new(y, 1, 1)
        .map_err(|_| AppError::bad_request_code("INVALID_YEAR", "Tahun tidak valid"))?;
    let last = Date::new(y, 12, 31)
        .map_err(|_| AppError::bad_request_code("INVALID_YEAR", "Tahun tidak valid"))?;
    Ok((first, last))
}

pub(in crate::modules::leave) async fn find_balances_for_user(
    pool: &PgPool,
    user_id: Uuid,
    year: i32,
) -> Result<Vec<LeaveBalanceRow>, AppError> {
    let (first, last) = year_bounds(year)?;
    let rows: Vec<LeaveBalanceDbRow> = sqlx::query_as(
        "SELECT lt.id AS leave_type_id, \
                lt.code, \
                lt.name, \
                COALESCE(lb.quota, lt.annual_quota, 0) AS quota, \
                COALESCE(u.used_days, 0)::int4 AS used \
         FROM leave_types lt \
         LEFT JOIN leave_balances lb \
           ON lb.leave_type_id = lt.id \
          AND lb.user_id = $1 \
          AND lb.year = $2 \
         LEFT JOIN ( \
           SELECT lr.leave_type_id, COUNT(DISTINCT ld.date)::int4 AS used_days \
           FROM leave_requests lr \
           INNER JOIN leave_days ld ON ld.leave_request_id = lr.id \
           WHERE lr.requester_id = $1 \
             AND lr.status = 'APPROVED' \
             AND lr.deleted_at IS NULL \
             AND ld.date >= $3 \
             AND ld.date <= $4 \
           GROUP BY lr.leave_type_id \
         ) u ON u.leave_type_id = lt.id \
         WHERE lt.deleted_at IS NULL \
           AND lt.is_active = true \
           AND lt.consumes_quota = true \
         ORDER BY lt.name ASC, lt.id ASC",
    )
    .bind(user_id)
    .bind(year)
    .bind(jiff_sqlx::Date::from(first))
    .bind(jiff_sqlx::Date::from(last))
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| LeaveBalanceRow {
            leave_type_id: row.leave_type_id,
            code: row.code,
            name: row.name,
            year,
            quota: row.quota,
            used: row.used,
            remaining: (row.quota - row.used).max(0),
        })
        .collect())
}

pub(in crate::modules::leave) async fn acquire_quota_lock_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    requester_id: Uuid,
    leave_type_id: Uuid,
    year: i32,
) -> Result<(), AppError> {
    let lock_key = format!("{requester_id}:{leave_type_id}:{year}");
    sqlx::query("SELECT pg_advisory_xact_lock($1::int4, hashtext($2))")
        .bind(LEAVE_QUOTA_LOCK_NS)
        .bind(lock_key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(in crate::modules::leave) async fn resolve_effective_quota_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    leave_type_id: Uuid,
    year: i32,
    default_quota: Option<i32>,
) -> Result<i32, AppError> {
    let override_quota: Option<i32> = sqlx::query_scalar(
        "SELECT quota FROM leave_balances WHERE user_id = $1 AND leave_type_id = $2 AND year = $3",
    )
    .bind(user_id)
    .bind(leave_type_id)
    .bind(year)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(override_quota.or(default_quota).unwrap_or(0))
}

pub(in crate::modules::leave) async fn count_used_days_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    requester_id: Uuid,
    leave_type_id: Uuid,
    year: i32,
) -> Result<i32, AppError> {
    let (first, last) = year_bounds(year)?;
    let used: i32 = sqlx::query_scalar(
        "SELECT COALESCE(COUNT(DISTINCT ld.date), 0)::int4 \
         FROM leave_days ld \
         INNER JOIN leave_requests lr ON lr.id = ld.leave_request_id \
         WHERE lr.requester_id = $1 \
           AND lr.leave_type_id = $2 \
           AND lr.status = 'APPROVED' \
           AND lr.deleted_at IS NULL \
           AND ld.date >= $3 \
           AND ld.date <= $4",
    )
    .bind(requester_id)
    .bind(leave_type_id)
    .bind(jiff_sqlx::Date::from(first))
    .bind(jiff_sqlx::Date::from(last))
    .fetch_one(&mut **tx)
    .await?;
    Ok(used)
}
