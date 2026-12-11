use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::{CashAccountDbRow, SELECT_COLS};
use crate::modules::cash_accounts::domain::CashAccountRow;
use crate::shared::enums::CashAccountType;

pub(in crate::modules::cash_accounts) async fn find_all(
    pool: &PgPool,
    account_type: Option<CashAccountType>,
    is_active: Option<bool>,
) -> Result<Vec<CashAccountRow>, AppError> {
    let type_str = account_type.map(CashAccountType::as_str);
    let sql = format!(
        "SELECT {SELECT_COLS} FROM cash_accounts \
         WHERE deleted_at IS NULL \
           AND ($1::text IS NULL OR type = $1) \
           AND ($2::bool IS NULL OR is_active = $2) \
         ORDER BY is_default DESC, code ASC, id ASC"
    );
    let rows: Vec<CashAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(type_str)
        .bind(is_active)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(CashAccountRow::try_from).collect()
}

pub async fn find_cash_account_by_id_tx<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<CashAccountRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql =
        format!("SELECT {SELECT_COLS} FROM cash_accounts WHERE id = $1 AND deleted_at IS NULL");
    let row: Option<CashAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    row.map(CashAccountRow::try_from).transpose()
}

pub async fn list_active_bank_accounts<'e, E>(executor: E) -> Result<Vec<CashAccountRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {SELECT_COLS} FROM cash_accounts \
         WHERE deleted_at IS NULL AND is_active = true AND type = 'BANK' \
         ORDER BY is_default DESC, code ASC, id ASC"
    );
    let rows: Vec<CashAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(CashAccountRow::try_from).collect()
}

pub(in crate::modules::cash_accounts) async fn find_by_code_tx<'e, E>(
    executor: E,
    code: &str,
) -> Result<Option<CashAccountRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql =
        format!("SELECT {SELECT_COLS} FROM cash_accounts WHERE code = $1 AND deleted_at IS NULL");
    let row: Option<CashAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(code)
        .fetch_optional(executor)
        .await?;
    row.map(CashAccountRow::try_from).transpose()
}

pub(in crate::modules::cash_accounts) async fn find_by_coa_account_id_tx<'e, E>(
    executor: E,
    coa_account_id: Uuid,
) -> Result<Option<CashAccountRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {SELECT_COLS} FROM cash_accounts WHERE coa_account_id = $1 AND deleted_at IS NULL"
    );
    let row: Option<CashAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(coa_account_id)
        .fetch_optional(executor)
        .await?;
    row.map(CashAccountRow::try_from).transpose()
}
