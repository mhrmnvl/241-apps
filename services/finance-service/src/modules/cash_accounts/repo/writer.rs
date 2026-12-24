use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    CashAccountDbRow, CreateCashAccountRepoInput, SELECT_COLS, UpdateCashAccountRepoInput,
    map_write_error,
};
use crate::modules::cash_accounts::domain::CashAccountRow;

pub(in crate::modules::cash_accounts) async fn clear_default_tx(
    tx: &mut Transaction<'_, Postgres>,
    exclude_id: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE cash_accounts SET is_default = false, updated_at = now() \
         WHERE is_default = true AND deleted_at IS NULL AND ($1::uuid IS NULL OR id <> $1)",
    )
    .bind(exclude_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in crate::modules::cash_accounts) async fn create_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateCashAccountRepoInput,
) -> Result<CashAccountRow, AppError> {
    let sql = format!(
        "INSERT INTO cash_accounts \
            (id, code, name, type, bank_name, account_number, account_holder, coa_account_id, is_default, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         RETURNING {SELECT_COLS}"
    );
    let row: CashAccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.account_type.as_str())
        .bind(input.bank_name.as_deref())
        .bind(input.account_number.as_deref())
        .bind(input.account_holder.as_deref())
        .bind(input.coa_account_id)
        .bind(input.is_default)
        .bind(input.is_active)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_write_error)?;
    CashAccountRow::try_from(row)
}

pub(in crate::modules::cash_accounts) async fn update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    input: &UpdateCashAccountRepoInput,
) -> Result<CashAccountRow, AppError> {
    let sql = format!(
        "UPDATE cash_accounts \
         SET code = $2, name = $3, type = $4, bank_name = $5, account_number = $6, \
             account_holder = $7, is_default = COALESCE($8, is_default), \
             is_active = COALESCE($9, is_active), updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {SELECT_COLS}"
    );
    let row: CashAccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.account_type.as_str())
        .bind(input.bank_name.as_deref())
        .bind(input.account_number.as_deref())
        .bind(input.account_holder.as_deref())
        .bind(input.is_default)
        .bind(input.is_active)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_write_error)?;
    CashAccountRow::try_from(row)
}

pub(in crate::modules::cash_accounts) async fn set_status(
    pool: &PgPool,
    id: Uuid,
    is_active: bool,
) -> Result<CashAccountRow, AppError> {
    let sql = format!(
        "UPDATE cash_accounts SET is_active = $2, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {SELECT_COLS}"
    );
    let row: CashAccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(is_active)
        .fetch_one(pool)
        .await?;
    CashAccountRow::try_from(row)
}
