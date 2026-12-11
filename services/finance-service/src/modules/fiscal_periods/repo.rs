use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{FiscalPeriod, month_date_range};
use crate::modules::ledger::acquire_advisory_locks_tx;
use crate::shared::enums::FiscalPeriodStatus;
use crate::shared::lock_keys::period_lock_key;

#[derive(FromRow)]
struct FiscalPeriodRow {
    id: Uuid,
    year: i32,
    month: i32,
    status: String,
    closed_by: Option<Uuid>,
    closed_at: Option<jiff_sqlx::Timestamp>,
    reopen_reason: Option<String>,
    reopened_by: Option<Uuid>,
    reopened_at: Option<jiff_sqlx::Timestamp>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<FiscalPeriodRow> for FiscalPeriod {
    type Error = AppError;

    fn try_from(row: FiscalPeriodRow) -> Result<Self, Self::Error> {
        let status: FiscalPeriodStatus = row
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid fiscal_period status: {err}")))?;
        Ok(Self {
            id: row.id,
            year: row.year,
            month: row.month,
            status,
            closed_by: row.closed_by,
            closed_at: row.closed_at.map(jiff_sqlx::Timestamp::to_jiff),
            reopen_reason: row.reopen_reason,
            reopened_by: row.reopened_by,
            reopened_at: row.reopened_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

const SELECT_COLS: &str = "id, year, month, status, closed_by, closed_at, reopen_reason, reopened_by, reopened_at, created_at, updated_at";

pub(super) async fn find_all(
    pool: &PgPool,
    year: Option<i32>,
) -> Result<Vec<FiscalPeriod>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM fiscal_periods \
         WHERE ($1::int IS NULL OR year = $1) \
         ORDER BY year DESC, month DESC, id ASC"
    );
    let rows: Vec<FiscalPeriodRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(year)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(FiscalPeriod::try_from).collect()
}

pub(super) async fn close(
    pool: &PgPool,
    year: i32,
    month: i32,
    actor_id: Uuid,
) -> Result<FiscalPeriod, AppError> {
    let (month_start, next_month_start) = month_date_range(year, month)?;
    let mut tx = pool.begin().await?;
    acquire_advisory_locks_tx(&mut tx, &[period_lock_key(year, month)]).await?;

    let existing: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id, status FROM fiscal_periods WHERE year = $1 AND month = $2")
            .bind(year)
            .bind(month)
            .fetch_optional(&mut *tx)
            .await?;

    if matches!(existing, Some((_, ref status)) if status == "CLOSED") {
        return Err(AppError::conflict(
            "PERIOD_CLOSED",
            format!("Periode fiskal {year:04}-{month:02} sudah ditutup"),
        ));
    }

    let pending_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cash_transactions \
         WHERE status = 'PENDING_APPROVAL' \
           AND transaction_date >= $1 \
           AND transaction_date < $2",
    )
    .bind(jiff_sqlx::Date::from(month_start))
    .bind(jiff_sqlx::Date::from(next_month_start))
    .fetch_one(&mut *tx)
    .await?;

    if pending_count > 0 {
        return Err(AppError::conflict(
            "PENDING_APPROVAL_EXISTS",
            "Tidak dapat menutup periode fiskal karena masih ada transaksi kas menunggu persetujuan",
        ));
    }

    let row =
        upsert_closed_period_tx(&mut tx, existing.map(|(id, _)| id), year, month, actor_id).await?;
    tx.commit().await?;
    FiscalPeriod::try_from(row)
}

async fn upsert_closed_period_tx(
    tx: &mut Transaction<'_, Postgres>,
    existing_id: Option<Uuid>,
    year: i32,
    month: i32,
    actor_id: Uuid,
) -> Result<FiscalPeriodRow, AppError> {
    if let Some(id) = existing_id {
        let sql = format!(
            "UPDATE fiscal_periods \
             SET status = 'CLOSED', closed_by = $1, closed_at = NOW(), updated_at = NOW() \
             WHERE id = $2 RETURNING {SELECT_COLS}"
        );
        return Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(actor_id)
            .bind(id)
            .fetch_one(&mut **tx)
            .await?);
    }
    let sql = format!(
        "INSERT INTO fiscal_periods (id, year, month, status, closed_by, closed_at) \
         VALUES ($1, $2, $3, 'CLOSED', $4, NOW()) RETURNING {SELECT_COLS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(year)
        .bind(month)
        .bind(actor_id)
        .fetch_one(&mut **tx)
        .await?)
}

pub(super) async fn reopen(
    pool: &PgPool,
    year: i32,
    month: i32,
    reopen_reason: &str,
    actor_id: Uuid,
) -> Result<FiscalPeriod, AppError> {
    let mut tx = pool.begin().await?;
    acquire_advisory_locks_tx(&mut tx, &[period_lock_key(year, month)]).await?;

    let existing: Option<(Uuid, String)> =
        sqlx::query_as("SELECT id, status FROM fiscal_periods WHERE year = $1 AND month = $2")
            .bind(year)
            .bind(month)
            .fetch_optional(&mut *tx)
            .await?;

    let Some((id, status)) = existing else {
        return Err(AppError::not_found("Periode fiskal tidak ditemukan"));
    };
    if status == "OPEN" {
        return Err(AppError::Conflict {
            code: None,
            message: "Periode fiskal sudah terbuka".to_owned(),
        });
    }

    let sql = format!(
        "UPDATE fiscal_periods \
         SET status = 'OPEN', reopen_reason = $1, reopened_by = $2, reopened_at = NOW(), updated_at = NOW() \
         WHERE id = $3 RETURNING {SELECT_COLS}"
    );
    let row: FiscalPeriodRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(reopen_reason)
        .bind(actor_id)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

    tx.commit().await?;
    FiscalPeriod::try_from(row)
}
