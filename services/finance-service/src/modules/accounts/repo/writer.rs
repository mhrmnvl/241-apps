use std::collections::HashSet;

use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    AccountDbRow, CreateAccountRepoInput, SELECT_COLS, UpdateAccountRepoInput,
    map_account_write_error,
};
use crate::modules::accounts::domain::AccountRow;
use crate::modules::ledger::acquire_advisory_locks_tx;
use crate::shared::enums::FundRestriction;
use crate::shared::lock_keys::cash_coa_alloc_lock_key;

pub(in crate::modules::accounts) async fn create(
    pool: &PgPool,
    input: &CreateAccountRepoInput,
) -> Result<AccountRow, AppError> {
    let sql = format!(
        "INSERT INTO accounts \
            (id, code, name, type, normal_balance, restriction, parent_id, is_posting, is_system, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, false, $9) \
         RETURNING {SELECT_COLS}"
    );
    let row: AccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.account_type.as_str())
        .bind(input.normal_balance.as_str())
        .bind(input.restriction.map(FundRestriction::as_str))
        .bind(input.parent_id)
        .bind(input.is_posting)
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| map_account_write_error(err, &input.code))?;
    AccountRow::try_from(row)
}

pub(in crate::modules::accounts) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateAccountRepoInput,
) -> Result<AccountRow, AppError> {
    let sql = format!(
        "UPDATE accounts \
         SET code = $2, name = $3, type = $4, normal_balance = $5, restriction = $6, \
             parent_id = $7, is_posting = $8, is_active = COALESCE($9, is_active), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {SELECT_COLS}"
    );
    let row: AccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.account_type.as_str())
        .bind(input.normal_balance.as_str())
        .bind(input.restriction.map(FundRestriction::as_str))
        .bind(input.parent_id)
        .bind(input.is_posting)
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| map_account_write_error(err, &input.code))?;
    AccountRow::try_from(row)
}

pub(in crate::modules::accounts) async fn set_status(
    pool: &PgPool,
    id: Uuid,
    is_active: bool,
) -> Result<AccountRow, AppError> {
    let sql = format!(
        "UPDATE accounts SET is_active = $2, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {SELECT_COLS}"
    );
    let row: AccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(is_active)
        .fetch_one(pool)
        .await?;
    AccountRow::try_from(row)
}

pub(in crate::modules::accounts) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE accounts SET deleted_at = NOW(), is_active = false, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn allocate_cash_posting_coa_tx(
    tx: &mut Transaction<'_, Postgres>,
    name: &str,
) -> Result<AccountRow, AppError> {
    acquire_advisory_locks_tx(tx, &[cash_coa_alloc_lock_key()]).await?;
    let header_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM accounts WHERE code = '1100' AND deleted_at IS NULL")
            .fetch_optional(&mut **tx)
            .await?;
    let Some(header_id) = header_id else {
        return Err(AppError::not_found("Akun induk COA 1100 tidak ditemukan"));
    };

    let used_rows: Vec<String> =
        sqlx::query_scalar("SELECT code FROM accounts WHERE code LIKE '11%'")
            .fetch_all(&mut **tx)
            .await?;
    let used: HashSet<String> = used_rows.into_iter().collect();
    let Some(next_code) = (1101..=1199)
        .map(|num| num.to_string())
        .find(|candidate| !used.contains(candidate))
    else {
        return Err(AppError::Conflict {
            code: None,
            message: "Tidak ada kode COA 11xx yang tersedia di bawah 1100".to_owned(),
        });
    };

    let sql = format!(
        "INSERT INTO accounts \
            (id, code, name, type, normal_balance, restriction, parent_id, is_posting, is_system, is_active) \
         VALUES ($1, $2, $3, 'ASSET', 'DEBIT', NULL, $4, true, false, true) \
         RETURNING {SELECT_COLS}"
    );
    let row: AccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(&next_code)
        .bind(name)
        .bind(header_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|err| map_account_write_error(err, &next_code))?;
    AccountRow::try_from(row)
}
