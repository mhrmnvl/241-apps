use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::ConcessionDbRow;
use crate::modules::fee_configs::domain::ConcessionRow;
use crate::shared::enums::DiscountType;

const SELECT_COLS: &str = "id, user_id, fee_type_id, discount_type, discount_value, \
    effective_from, effective_to, reason, is_active, approved_by_id, created_at, updated_at";

pub(in crate::modules::fee_configs) struct CreateConcessionRepoInput {
    pub user_id: Uuid,
    pub fee_type_id: Uuid,
    pub discount_type: DiscountType,
    pub discount_value: i64,
    pub effective_from: Date,
    pub effective_to: Option<Date>,
    pub reason: String,
    pub is_active: bool,
    pub approved_by_id: Uuid,
}

pub(in crate::modules::fee_configs) struct UpdateConcessionRepoInput {
    pub discount_type: DiscountType,
    pub discount_value: i64,
    pub effective_from: Date,
    pub effective_to: Option<Date>,
    pub reason: String,
    pub is_active: bool,
    pub approved_by_id: Uuid,
}

pub(in crate::modules::fee_configs) async fn list_concessions(
    pool: &PgPool,
    user_id: Option<Uuid>,
    fee_type_id: Option<Uuid>,
    is_active: Option<bool>,
) -> Result<Vec<ConcessionRow>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM student_fee_concessions \
         WHERE ($1::uuid IS NULL OR user_id = $1) \
           AND ($2::uuid IS NULL OR fee_type_id = $2) \
           AND ($3::bool IS NULL OR is_active = $3) \
         ORDER BY created_at DESC, id DESC"
    );
    let rows: Vec<ConcessionDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(fee_type_id)
        .bind(is_active)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ConcessionRow::try_from).collect()
}

pub async fn list_active_concessions<'e, E>(
    executor: E,
    user_id: Option<Uuid>,
    fee_type_id: Option<Uuid>,
) -> Result<Vec<ConcessionRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {SELECT_COLS} FROM student_fee_concessions \
         WHERE is_active = true \
           AND ($1::uuid IS NULL OR user_id = $1) \
           AND ($2::uuid IS NULL OR fee_type_id = $2) \
         ORDER BY created_at DESC, id DESC"
    );
    let rows: Vec<ConcessionDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(fee_type_id)
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(ConcessionRow::try_from).collect()
}

pub(in crate::modules::fee_configs) async fn find_concession_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<ConcessionRow>, AppError> {
    let sql = format!("SELECT {SELECT_COLS} FROM student_fee_concessions WHERE id = $1 FOR UPDATE");
    let row: Option<ConcessionDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(ConcessionRow::try_from).transpose()
}

pub(in crate::modules::fee_configs) async fn insert_concession(
    pool: &PgPool,
    input: &CreateConcessionRepoInput,
) -> Result<ConcessionRow, AppError> {
    let sql = format!(
        "INSERT INTO student_fee_concessions \
            (id, user_id, fee_type_id, discount_type, discount_value, effective_from, \
             effective_to, reason, is_active, approved_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         RETURNING {SELECT_COLS}"
    );
    let row: ConcessionDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(input.user_id)
        .bind(input.fee_type_id)
        .bind(input.discount_type.as_str())
        .bind(input.discount_value)
        .bind(jiff_sqlx::Date::from(input.effective_from))
        .bind((input.effective_to).map(jiff_sqlx::Date::from))
        .bind(&input.reason)
        .bind(input.is_active)
        .bind(input.approved_by_id)
        .fetch_one(pool)
        .await?;
    ConcessionRow::try_from(row)
}

pub(in crate::modules::fee_configs) async fn update_concession_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    input: &UpdateConcessionRepoInput,
) -> Result<ConcessionRow, AppError> {
    let sql = format!(
        "UPDATE student_fee_concessions \
         SET discount_type = $2, discount_value = $3, effective_from = $4, effective_to = $5, \
             reason = $6, is_active = $7, approved_by_id = $8, updated_at = NOW() \
         WHERE id = $1 \
         RETURNING {SELECT_COLS}"
    );
    let row: ConcessionDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(input.discount_type.as_str())
        .bind(input.discount_value)
        .bind(jiff_sqlx::Date::from(input.effective_from))
        .bind((input.effective_to).map(jiff_sqlx::Date::from))
        .bind(&input.reason)
        .bind(input.is_active)
        .bind(input.approved_by_id)
        .fetch_one(&mut **tx)
        .await?;
    ConcessionRow::try_from(row)
}
