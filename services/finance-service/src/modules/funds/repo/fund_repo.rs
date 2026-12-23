use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::{FundDbRow, FundUpdateInput, FundWriteInput, map_unique_error};
use crate::modules::funds::domain::{FundRow, FundUsage};
use crate::shared::enums::{FundKind, FundRestriction};

const SELECT_COLS: &str = "id, code, name, restriction, kind, description, is_system, \
    is_active, sort_order, created_at, updated_at";

#[derive(FromRow)]
struct UsageRow {
    has_journal_lines: bool,
    has_other_references: bool,
}

pub(in crate::modules::funds) async fn find_all(
    pool: &PgPool,
    is_active: Option<bool>,
    kind: Option<FundKind>,
    restriction: Option<FundRestriction>,
) -> Result<Vec<FundRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM funds \
         WHERE deleted_at IS NULL \
           AND ($1::bool IS NULL OR is_active = $1) \
           AND ($2::text IS NULL OR kind = $2) \
           AND ($3::text IS NULL OR restriction = $3) \
         ORDER BY sort_order ASC, code ASC, id ASC"
    );
    let rows: Vec<FundDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(is_active)
        .bind(kind.map(FundKind::as_str))
        .bind(restriction.map(FundRestriction::as_str))
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(FundRow::try_from).collect()
}

pub async fn find_fund_by_id_tx<'e, E>(executor: E, id: Uuid) -> Result<Option<FundRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("SELECT {SELECT_COLS} FROM funds WHERE id = $1 AND deleted_at IS NULL");
    let row: Option<FundDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    row.map(FundRow::try_from).transpose()
}

pub async fn find_fund_by_code_tx<'e, E>(
    executor: E,
    code: &str,
) -> Result<Option<FundRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("SELECT {SELECT_COLS} FROM funds WHERE code = $1 AND deleted_at IS NULL");
    let row: Option<FundDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(code)
        .fetch_optional(executor)
        .await?;
    row.map(FundRow::try_from).transpose()
}

pub async fn find_funds_by_ids_tx<'e, E>(
    executor: E,
    ids: &[Uuid],
) -> Result<Vec<FundRow>, AppError>
where
    E: PgExecutor<'e>,
{
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {SELECT_COLS} FROM funds \
         WHERE id = ANY($1) AND deleted_at IS NULL \
         ORDER BY sort_order ASC, code ASC, id ASC"
    );
    let rows: Vec<FundDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(FundRow::try_from).collect()
}

pub(in crate::modules::funds) async fn create(
    pool: &PgPool,
    input: &FundWriteInput,
) -> Result<FundRow, AppError> {
    let sql = format!(
        "INSERT INTO funds \
            (id, code, name, restriction, kind, description, is_system, is_active, sort_order) \
         VALUES ($1, $2, $3, $4, $5, $6, false, $7, $8) \
         RETURNING {SELECT_COLS}"
    );
    let row: FundDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.restriction.as_str())
        .bind(input.kind.as_str())
        .bind(input.description.as_deref())
        .bind(input.is_active)
        .bind(input.sort_order)
        .fetch_one(pool)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_FUND_CODE").with("code", &input.code),
            )
        })?;
    FundRow::try_from(row)
}

pub(in crate::modules::funds) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &FundUpdateInput,
) -> Result<FundRow, AppError> {
    let sql = format!(
        "UPDATE funds \
         SET code = $2, name = $3, restriction = $4, kind = $5, description = $6, \
             sort_order = $7, is_active = COALESCE($8, is_active), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {SELECT_COLS}"
    );
    let row: FundDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.restriction.as_str())
        .bind(input.kind.as_str())
        .bind(input.description.as_deref())
        .bind(input.sort_order)
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_FUND_CODE").with("code", &input.code),
            )
        })?;
    FundRow::try_from(row)
}

pub(in crate::modules::funds) async fn set_status(
    pool: &PgPool,
    id: Uuid,
    is_active: bool,
) -> Result<FundRow, AppError> {
    let sql = format!(
        "UPDATE funds SET is_active = $2, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {SELECT_COLS}"
    );
    let row: FundDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(is_active)
        .fetch_one(pool)
        .await?;
    FundRow::try_from(row)
}

pub(in crate::modules::funds) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE funds SET deleted_at = NOW(), is_active = false, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub(in crate::modules::funds) async fn get_usage(
    pool: &PgPool,
    id: Uuid,
) -> Result<FundUsage, AppError> {
    let row: UsageRow = sqlx::query_as(
        "SELECT \
            EXISTS(SELECT 1 FROM journal_lines WHERE fund_id = $1) AS has_journal_lines, \
            ( \
                EXISTS(SELECT 1 FROM transaction_categories WHERE fund_id = $1 AND deleted_at IS NULL) \
                OR EXISTS(SELECT 1 FROM cash_transactions WHERE fund_id = $1) \
                OR EXISTS(SELECT 1 FROM cash_transfers WHERE fund_id = $1) \
                OR EXISTS(SELECT 1 FROM fund_transfers WHERE from_fund_id = $1 OR to_fund_id = $1) \
                OR EXISTS(SELECT 1 FROM fee_types WHERE fund_id = $1 AND deleted_at IS NULL) \
                OR EXISTS(SELECT 1 FROM budget_lines WHERE fund_id = $1) \
                OR EXISTS(SELECT 1 FROM student_bill_items WHERE fund_id = $1) \
            ) AS has_other_references",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(FundUsage {
        has_journal_lines: row.has_journal_lines,
        has_other_references: row.has_other_references,
    })
}
