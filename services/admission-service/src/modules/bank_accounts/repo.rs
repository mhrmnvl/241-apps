use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::BankAccountRow;

const SELECT_COLS: &str =
    "id, bank_name, account_number, account_holder, sort_order, is_active, created_at, updated_at";

#[derive(Debug, FromRow)]
struct BankAccountDbRow {
    id: Uuid,
    bank_name: String,
    account_number: String,
    account_holder: String,
    sort_order: i32,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<BankAccountDbRow> for BankAccountRow {
    fn from(row: BankAccountDbRow) -> Self {
        Self {
            id: row.id,
            bank_name: row.bank_name,
            account_number: row.account_number,
            account_holder: row.account_holder,
            sort_order: row.sort_order,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

pub(super) async fn list_all(pool: &PgPool) -> Result<Vec<BankAccountRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM admission_bank_accounts \
         WHERE deleted_at IS NULL \
         ORDER BY sort_order ASC, bank_name ASC, id ASC"
    );
    let rows: Vec<BankAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(BankAccountRow::from).collect())
}

pub(crate) async fn list_active_bank_accounts(
    pool: &PgPool,
) -> Result<Vec<BankAccountRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM admission_bank_accounts \
         WHERE deleted_at IS NULL AND is_active = true \
         ORDER BY sort_order ASC, bank_name ASC, id ASC"
    );
    let rows: Vec<BankAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(BankAccountRow::from).collect())
}

pub(super) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<BankAccountRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM admission_bank_accounts WHERE id = $1 AND deleted_at IS NULL"
    );
    let row: Option<BankAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(BankAccountRow::from))
}

pub(crate) async fn find_active_bank_account(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<BankAccountRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM admission_bank_accounts \
         WHERE id = $1 AND deleted_at IS NULL AND is_active = true"
    );
    let row: Option<BankAccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(BankAccountRow::from))
}

pub(super) async fn create(
    pool: &PgPool,
    bank_name: &str,
    account_number: &str,
    account_holder: &str,
    sort_order: i32,
    is_active: bool,
) -> Result<BankAccountRow, AppError> {
    let sql = format!(
        "INSERT INTO admission_bank_accounts \
            (id, bank_name, account_number, account_holder, sort_order, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING {SELECT_COLS}"
    );
    let row: BankAccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(bank_name)
        .bind(account_number)
        .bind(account_holder)
        .bind(sort_order)
        .bind(is_active)
        .fetch_one(pool)
        .await?;
    Ok(BankAccountRow::from(row))
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    bank_name: &str,
    account_number: &str,
    account_holder: &str,
    sort_order: i32,
    is_active: bool,
) -> Result<BankAccountRow, AppError> {
    let sql = format!(
        "UPDATE admission_bank_accounts \
         SET bank_name = $2, account_number = $3, account_holder = $4, \
             sort_order = $5, is_active = $6, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {SELECT_COLS}"
    );
    let row: BankAccountDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(bank_name)
        .bind(account_number)
        .bind(account_holder)
        .bind(sort_order)
        .bind(is_active)
        .fetch_one(pool)
        .await?;
    Ok(BankAccountRow::from(row))
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let res = sqlx::query(
        "UPDATE admission_bank_accounts \
         SET deleted_at = now(), is_active = false, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("BANK_ACCOUNT_NOT_FOUND"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn lists_active_accounts_and_excludes_soft_deleted(pool: PgPool) -> TestResult {
        let a1 = create(&pool, "BSI", "7123456789", "MTs 241", 2, true).await?;
        let a2 = create(&pool, "BRI", "1122334455", "MTs 241", 1, false).await?;
        assert_eq!(list_all(&pool).await?.len(), 2);
        let active = list_active_bank_accounts(&pool).await?;
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].id, a1.id);
        assert!(find_active_bank_account(&pool, a1.id).await?.is_some());
        assert!(find_active_bank_account(&pool, a2.id).await?.is_none());

        soft_delete(&pool, a1.id).await?;
        assert!(find_by_id(&pool, a1.id).await?.is_none());
        assert_eq!(list_active_bank_accounts(&pool).await?, Vec::new());
        Ok(())
    }
}
