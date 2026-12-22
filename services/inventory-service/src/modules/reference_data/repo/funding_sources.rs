use platform_core::error::AppError;
use platform_core::patch::PatchField;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::map_pg_delete_err;
use crate::modules::reference_data::domain::InventoryFundingSourceDto;

#[derive(FromRow)]
struct FundingSourceRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    created_at: jiff_sqlx::Timestamp,
}

impl From<FundingSourceRow> for InventoryFundingSourceDto {
    fn from(row: FundingSourceRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            description: row.description,
            created_at: row.created_at.to_jiff(),
        }
    }
}

pub(in crate::modules::reference_data) async fn list<'e, E: PgExecutor<'e>>(
    executor: E,
    search: Option<&str>,
) -> Result<Vec<InventoryFundingSourceDto>, AppError> {
    let pattern = contains_pattern(search);
    let rows: Vec<FundingSourceRow> = sqlx::query_as(
        "SELECT id, code, name, description, created_at
         FROM inventory_funding_sources
         WHERE ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')
         ORDER BY name ASC, id ASC",
    )
    .bind(pattern)
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .map(InventoryFundingSourceDto::from)
        .collect())
}

pub(in crate::modules::reference_data) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
    description: Option<&str>,
) -> Result<InventoryFundingSourceDto, AppError> {
    let row: FundingSourceRow = sqlx::query_as(
        "INSERT INTO inventory_funding_sources (code, name, description)
         VALUES ($1, $2, $3)
         RETURNING id, code, name, description, created_at",
    )
    .bind(code)
    .bind(name)
    .bind(description)
    .fetch_one(pool)
    .await?;
    Ok(InventoryFundingSourceDto::from(row))
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    code: Option<&str>,
    name: Option<&str>,
    description: &PatchField<String>,
) -> Result<InventoryFundingSourceDto, AppError> {
    let row: Option<FundingSourceRow> = sqlx::query_as(
        "UPDATE inventory_funding_sources
         SET code = COALESCE($2, code),
             name = COALESCE($3, name),
             description = CASE WHEN $4 THEN $5 ELSE description END
         WHERE id = $1
         RETURNING id, code, name, description, created_at",
    )
    .bind(id)
    .bind(code)
    .bind(name)
    .bind(description.is_changed())
    .bind(description.value())
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Sumber dana inventaris tidak ditemukan"))?;
    Ok(InventoryFundingSourceDto::from(row))
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query("DELETE FROM inventory_funding_sources WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(map_pg_delete_err)?
        .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found(
            "Sumber dana inventaris tidak ditemukan",
        ));
    }
    Ok(())
}
