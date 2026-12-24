use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};

use crate::shared::date::period_of_date;
use crate::shared::enums::DocPrefix;
use crate::shared::lock_keys::{period_lock_key, sort_lock_keys};

pub async fn acquire_advisory_locks_tx(
    tx: &mut Transaction<'_, Postgres>,
    keys: &[String],
) -> Result<(), AppError> {
    for key in sort_lock_keys(keys.iter().cloned()) {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(&key)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

pub async fn assert_open_period_tx(
    tx: &mut Transaction<'_, Postgres>,
    date: Date,
) -> Result<(), AppError> {
    verify_open_period_tx(tx, date, true).await
}

pub(super) async fn verify_open_period_tx(
    tx: &mut Transaction<'_, Postgres>,
    date: Date,
    lock_period: bool,
) -> Result<(), AppError> {
    let (year, month, _) = period_of_date(date);
    if !(2000..=2100).contains(&year) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "transactionYear")
            .with("min", 2000)
            .with("max", 2100));
    }
    if lock_period {
        acquire_advisory_locks_tx(tx, &[period_lock_key(year, month)]).await?;
    }
    let existing: Option<String> =
        sqlx::query_scalar("SELECT status FROM fiscal_periods WHERE year = $1 AND month = $2")
            .bind(year)
            .bind(month)
            .fetch_optional(&mut **tx)
            .await?;

    let status = if let Some(status) = existing {
        status
    } else {
        sqlx::query(
            "INSERT INTO fiscal_periods (year, month, status) \
             VALUES ($1, $2, 'OPEN') ON CONFLICT (year, month) DO NOTHING",
        )
        .bind(year)
        .bind(month)
        .execute(&mut **tx)
        .await?;
        sqlx::query_scalar("SELECT status FROM fiscal_periods WHERE year = $1 AND month = $2")
            .bind(year)
            .bind(month)
            .fetch_one(&mut **tx)
            .await?
    };

    if status == "CLOSED" {
        return Err(AppError::conflict("PERIOD_CLOSED")
            .with("year", year)
            .with("month", month));
    }
    Ok(())
}

pub async fn next_document_number_tx(
    tx: &mut Transaction<'_, Postgres>,
    prefix: DocPrefix,
    date: Date,
) -> Result<String, AppError> {
    let (_, _, period_key) = period_of_date(date);
    let last_value: i32 = sqlx::query_scalar(
        "INSERT INTO document_sequences (prefix, period_key, last_value, updated_at) \
         VALUES ($1, $2, 1, now()) \
         ON CONFLICT (prefix, period_key) \
         DO UPDATE SET last_value = document_sequences.last_value + 1, updated_at = now() \
         RETURNING last_value",
    )
    .bind(prefix.as_str())
    .bind(&period_key)
    .fetch_one(&mut **tx)
    .await?;
    Ok(format!("{}-{period_key}-{last_value:04}", prefix.as_str()))
}
