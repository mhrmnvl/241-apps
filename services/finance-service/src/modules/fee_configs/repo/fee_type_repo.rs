use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{FeeTypeDbRow, map_unique_error};
use crate::modules::fee_configs::domain::FeeTypeRow;
use crate::shared::enums::BillingCycle;

const SELECT_COLS: &str = "id, code, name, fund_id, category_id, receivable_coa_id, \
    revenue_coa_id, billing_cycle, default_amount, is_active, created_at, updated_at";

pub(in crate::modules::fee_configs) struct ListFeeTypesFilter {
    pub is_active: Option<bool>,
    pub fund_id: Option<Uuid>,
    pub billing_cycle: Option<BillingCycle>,
    pub search_pattern: Option<String>,
}

pub(in crate::modules::fee_configs) struct FeeTypeWriteInput {
    pub code: String,
    pub name: String,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub receivable_coa_id: Uuid,
    pub revenue_coa_id: Uuid,
    pub billing_cycle: BillingCycle,
    pub default_amount: i64,
    pub is_active: bool,
}

pub(in crate::modules::fee_configs) async fn list_fee_types(
    pool: &PgPool,
    filter: &ListFeeTypesFilter,
) -> Result<Vec<FeeTypeRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM fee_types \
         WHERE deleted_at IS NULL \
           AND ($1::bool IS NULL OR is_active = $1) \
           AND ($2::uuid IS NULL OR fund_id = $2) \
           AND ($3::text IS NULL OR billing_cycle = $3) \
           AND ($4::text IS NULL OR code ILIKE $4 ESCAPE '\\' OR name ILIKE $4 ESCAPE '\\') \
         ORDER BY code ASC, id ASC"
    );
    let rows: Vec<FeeTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.is_active)
        .bind(filter.fund_id)
        .bind(filter.billing_cycle.map(BillingCycle::as_str))
        .bind(filter.search_pattern.as_deref())
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(FeeTypeRow::try_from).collect()
}

pub async fn find_fee_type_by_id<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<FeeTypeRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("SELECT {SELECT_COLS} FROM fee_types WHERE id = $1 AND deleted_at IS NULL");
    let row: Option<FeeTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(executor)
        .await?;
    row.map(FeeTypeRow::try_from).transpose()
}

pub(in crate::modules::fee_configs) async fn find_fee_type_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<FeeTypeRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM fee_types WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    );
    let row: Option<FeeTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(FeeTypeRow::try_from).transpose()
}

pub async fn find_fee_types_by_ids<'e, E>(
    executor: E,
    ids: &[Uuid],
) -> Result<Vec<FeeTypeRow>, AppError>
where
    E: PgExecutor<'e>,
{
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {SELECT_COLS} FROM fee_types \
         WHERE id = ANY($1) AND deleted_at IS NULL \
         ORDER BY code ASC, id ASC"
    );
    let rows: Vec<FeeTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(FeeTypeRow::try_from).collect()
}

pub(in crate::modules::fee_configs) async fn find_fee_type_by_code<'e, E>(
    executor: E,
    code: &str,
) -> Result<Option<FeeTypeRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("SELECT {SELECT_COLS} FROM fee_types WHERE code = $1 AND deleted_at IS NULL");
    let row: Option<FeeTypeDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(code)
        .fetch_optional(executor)
        .await?;
    row.map(FeeTypeRow::try_from).transpose()
}

pub(in crate::modules::fee_configs) async fn insert_fee_type(
    pool: &PgPool,
    input: &FeeTypeWriteInput,
) -> Result<FeeTypeRow, AppError> {
    let sql = format!(
        "INSERT INTO fee_types \
            (id, code, name, fund_id, category_id, receivable_coa_id, revenue_coa_id, \
             billing_cycle, default_amount, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         RETURNING {SELECT_COLS}"
    );
    let row: FeeTypeDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.fund_id)
        .bind(input.category_id)
        .bind(input.receivable_coa_id)
        .bind(input.revenue_coa_id)
        .bind(input.billing_cycle.as_str())
        .bind(input.default_amount)
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_FEE_TYPE_CODE").with("code", &input.code),
            )
        })?;
    FeeTypeRow::try_from(row)
}

pub(in crate::modules::fee_configs) async fn update_fee_type_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    input: &FeeTypeWriteInput,
) -> Result<FeeTypeRow, AppError> {
    let sql = format!(
        "UPDATE fee_types \
         SET code = $2, name = $3, fund_id = $4, category_id = $5, receivable_coa_id = $6, \
             revenue_coa_id = $7, billing_cycle = $8, default_amount = $9, is_active = $10, \
             updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {SELECT_COLS}"
    );
    let row: FeeTypeDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.fund_id)
        .bind(input.category_id)
        .bind(input.receivable_coa_id)
        .bind(input.revenue_coa_id)
        .bind(input.billing_cycle.as_str())
        .bind(input.default_amount)
        .bind(input.is_active)
        .fetch_one(&mut **tx)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_FEE_TYPE_CODE").with("code", &input.code),
            )
        })?;
    FeeTypeRow::try_from(row)
}
