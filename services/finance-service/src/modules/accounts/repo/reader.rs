use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::{AccountDbRow, ListAccountsFilter, SELECT_COLS};
use crate::modules::accounts::domain::{AccountRow, AccountUsage};
use crate::shared::enums::AccountType;

#[derive(FromRow)]
struct UsageRow {
    has_children: bool,
    has_posting_references: bool,
}

pub(in crate::modules::accounts) async fn find_all(
    pool: &PgPool,
    filter: &ListAccountsFilter,
) -> Result<Vec<AccountRow>, AppError> {
    let type_str = filter.account_type.map(AccountType::as_str);
    let sql = format!(
        "SELECT {SELECT_COLS} FROM accounts \
         WHERE deleted_at IS NULL \
           AND ($1::text IS NULL OR type = $1) \
           AND ($2::bool IS NULL OR is_posting = $2) \
           AND ($3::bool IS NULL OR is_active = $3) \
           AND ($4::text IS NULL OR code ILIKE $4 ESCAPE '\\' OR name ILIKE $4 ESCAPE '\\') \
         ORDER BY code ASC, id ASC"
    );
    let rows: Vec<AccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(type_str)
        .bind(filter.is_posting)
        .bind(filter.is_active)
        .bind(filter.search_pattern.as_deref())
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(AccountRow::try_from).collect()
}

pub async fn find_account_by_id_tx<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<AccountRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("SELECT {SELECT_COLS} FROM accounts WHERE id = $1 AND deleted_at IS NULL");
    let row: Option<AccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    row.map(AccountRow::try_from).transpose()
}

pub async fn find_account_by_code_tx<'e, E>(
    executor: E,
    code: &str,
) -> Result<Option<AccountRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("SELECT {SELECT_COLS} FROM accounts WHERE code = $1 AND deleted_at IS NULL");
    let row: Option<AccountDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(code)
        .fetch_optional(executor)
        .await?;
    row.map(AccountRow::try_from).transpose()
}

pub(in crate::modules::accounts) async fn would_create_cycle(
    pool: &PgPool,
    account_id: Uuid,
    candidate_parent_id: Uuid,
) -> Result<bool, AppError> {
    let creates_cycle: bool = sqlx::query_scalar(
        "WITH RECURSIVE ancestors(id, parent_id, visited) AS ( \
            SELECT id, parent_id, ARRAY[id] \
            FROM accounts \
            WHERE id = $1 AND deleted_at IS NULL \
            UNION ALL \
            SELECT a.id, a.parent_id, anc.visited || a.id \
            FROM accounts a \
            JOIN ancestors anc ON a.id = anc.parent_id \
            WHERE a.deleted_at IS NULL AND NOT (a.id = ANY(anc.visited)) \
         ) \
         SELECT EXISTS (SELECT 1 FROM ancestors WHERE id = $2)",
    )
    .bind(candidate_parent_id)
    .bind(account_id)
    .fetch_one(pool)
    .await?;
    Ok(creates_cycle)
}

pub(in crate::modules::accounts) async fn get_usage(
    pool: &PgPool,
    id: Uuid,
) -> Result<AccountUsage, AppError> {
    let row: UsageRow = sqlx::query_as(
        "SELECT \
            EXISTS(SELECT 1 FROM accounts WHERE parent_id = $1 AND deleted_at IS NULL) AS has_children, \
            ( \
                EXISTS(SELECT 1 FROM cash_accounts WHERE coa_account_id = $1 AND deleted_at IS NULL) \
                OR EXISTS(SELECT 1 FROM transaction_categories WHERE coa_account_id = $1 AND deleted_at IS NULL) \
                OR EXISTS(SELECT 1 FROM fee_types WHERE (receivable_coa_id = $1 OR revenue_coa_id = $1) AND deleted_at IS NULL) \
                OR EXISTS(SELECT 1 FROM student_bill_items WHERE receivable_coa_id = $1 OR revenue_coa_id = $1) \
                OR EXISTS(SELECT 1 FROM journal_lines WHERE account_id = $1) \
            ) AS has_posting_references",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(AccountUsage {
        has_children: row.has_children,
        has_posting_references: row.has_posting_references,
    })
}
