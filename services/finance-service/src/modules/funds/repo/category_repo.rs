use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::{CategoryDbRow, CategoryUpdateInput, CategoryWriteInput, map_unique_error};
use crate::modules::funds::domain::CategoryRow;
use crate::shared::enums::{CategoryDirection, CategoryScope};

const SELECT_COLS: &str = "id, fund_id, code, name, direction, scope, coa_account_id, \
    is_active, created_at, updated_at";

pub(in crate::modules::funds) async fn list_categories(
    pool: &PgPool,
    fund_id: Option<Uuid>,
    direction: Option<CategoryDirection>,
    scope: Option<CategoryScope>,
    is_active: Option<bool>,
) -> Result<Vec<CategoryRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM transaction_categories \
         WHERE deleted_at IS NULL \
           AND ($1::uuid IS NULL OR fund_id = $1) \
           AND ($2::text IS NULL OR direction = $2) \
           AND ($3::text IS NULL OR scope = $3) \
           AND ($4::bool IS NULL OR is_active = $4) \
         ORDER BY direction ASC, code ASC, id ASC"
    );
    let rows: Vec<CategoryDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(fund_id)
        .bind(direction.map(CategoryDirection::as_str))
        .bind(scope.map(CategoryScope::as_str))
        .bind(is_active)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(CategoryRow::try_from).collect()
}

pub async fn find_category_by_id_tx<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<CategoryRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {SELECT_COLS} FROM transaction_categories WHERE id = $1 AND deleted_at IS NULL"
    );
    let row: Option<CategoryDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    row.map(CategoryRow::try_from).transpose()
}

pub async fn list_active_categories_by_fund_ids_tx<'e, E>(
    executor: E,
    fund_ids: &[Uuid],
) -> Result<Vec<CategoryRow>, AppError>
where
    E: PgExecutor<'e>,
{
    if fund_ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {SELECT_COLS} FROM transaction_categories \
         WHERE fund_id = ANY($1) AND deleted_at IS NULL AND is_active = true \
         ORDER BY fund_id ASC, direction ASC, code ASC, id ASC"
    );
    let rows: Vec<CategoryDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(fund_ids)
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(CategoryRow::try_from).collect()
}

pub(in crate::modules::funds) async fn find_by_id_in_fund(
    pool: &PgPool,
    id: Uuid,
    fund_id: Uuid,
) -> Result<Option<CategoryRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM transaction_categories \
         WHERE id = $1 AND fund_id = $2 AND deleted_at IS NULL"
    );
    let row: Option<CategoryDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(fund_id)
        .fetch_optional(pool)
        .await?;
    row.map(CategoryRow::try_from).transpose()
}

pub(in crate::modules::funds) async fn find_by_code_in_fund(
    pool: &PgPool,
    fund_id: Uuid,
    code: &str,
) -> Result<Option<CategoryRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM transaction_categories \
         WHERE fund_id = $1 AND code = $2 AND deleted_at IS NULL"
    );
    let row: Option<CategoryDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(fund_id)
        .bind(code)
        .fetch_optional(pool)
        .await?;
    row.map(CategoryRow::try_from).transpose()
}

pub(in crate::modules::funds) async fn create(
    pool: &PgPool,
    input: &CategoryWriteInput,
) -> Result<CategoryRow, AppError> {
    let sql = format!(
        "INSERT INTO transaction_categories \
            (id, fund_id, code, name, direction, scope, coa_account_id, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING {SELECT_COLS}"
    );
    let row: CategoryDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(input.fund_id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.direction.as_str())
        .bind(input.scope.as_str())
        .bind(input.coa_account_id)
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_CATEGORY_CODE").with("code", &input.code),
            )
        })?;
    CategoryRow::try_from(row)
}

pub(in crate::modules::funds) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &CategoryUpdateInput,
) -> Result<CategoryRow, AppError> {
    let sql = format!(
        "UPDATE transaction_categories \
         SET code = $2, name = $3, direction = $4, scope = $5, coa_account_id = $6, \
             is_active = COALESCE($7, is_active), updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {SELECT_COLS}"
    );
    let row: CategoryDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.direction.as_str())
        .bind(input.scope.as_str())
        .bind(input.coa_account_id)
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_CATEGORY_CODE").with("code", &input.code),
            )
        })?;
    CategoryRow::try_from(row)
}

pub(in crate::modules::funds) async fn set_status(
    pool: &PgPool,
    id: Uuid,
    is_active: bool,
) -> Result<CategoryRow, AppError> {
    let sql = format!(
        "UPDATE transaction_categories SET is_active = $2, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {SELECT_COLS}"
    );
    let row: CategoryDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(is_active)
        .fetch_one(pool)
        .await?;
    CategoryRow::try_from(row)
}
