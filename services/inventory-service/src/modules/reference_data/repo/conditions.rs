use platform_core::error::AppError;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::map_pg_delete_err;
use crate::modules::reference_data::domain::InventoryConditionDto;

#[derive(FromRow)]
struct ConditionRow {
    id: Uuid,
    code: String,
    name: String,
    is_usable: bool,
    created_at: jiff_sqlx::Timestamp,
}

impl From<ConditionRow> for InventoryConditionDto {
    fn from(row: ConditionRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            is_usable: row.is_usable,
            created_at: row.created_at.to_jiff(),
        }
    }
}

pub(in crate::modules::reference_data) async fn list<'e, E: PgExecutor<'e>>(
    executor: E,
    search: Option<&str>,
) -> Result<Vec<InventoryConditionDto>, AppError> {
    let pattern = contains_pattern(search);
    let rows: Vec<ConditionRow> = sqlx::query_as(
        "SELECT id, code, name, is_usable, created_at
         FROM inventory_conditions
         WHERE ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')
         ORDER BY name ASC, id ASC",
    )
    .bind(pattern)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().map(InventoryConditionDto::from).collect())
}

pub(in crate::modules::reference_data) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
    is_usable: bool,
) -> Result<InventoryConditionDto, AppError> {
    let row: ConditionRow = sqlx::query_as(
        "INSERT INTO inventory_conditions (code, name, is_usable)
         VALUES ($1, $2, $3)
         RETURNING id, code, name, is_usable, created_at",
    )
    .bind(code)
    .bind(name)
    .bind(is_usable)
    .fetch_one(pool)
    .await?;
    Ok(InventoryConditionDto::from(row))
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    code: Option<&str>,
    name: Option<&str>,
    is_usable: Option<bool>,
) -> Result<InventoryConditionDto, AppError> {
    let row: Option<ConditionRow> = sqlx::query_as(
        "UPDATE inventory_conditions
         SET code = COALESCE($2, code),
             name = COALESCE($3, name),
             is_usable = COALESCE($4, is_usable)
         WHERE id = $1
         RETURNING id, code, name, is_usable, created_at",
    )
    .bind(id)
    .bind(code)
    .bind(name)
    .bind(is_usable)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Kondisi inventaris tidak ditemukan"))?;
    Ok(InventoryConditionDto::from(row))
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query("DELETE FROM inventory_conditions WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(map_pg_delete_err)?
        .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Kondisi inventaris tidak ditemukan"));
    }
    Ok(())
}
