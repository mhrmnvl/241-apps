use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::map_pg_delete_err;
use crate::modules::reference_data::domain::{InventoryCategoryDto, bps_to_percent, ilike_pattern};

#[derive(FromRow)]
struct CategoryRow {
    id: Uuid,
    code: String,
    name: String,
    parent_id: Option<Uuid>,
    depreciation_rate_bps: i16,
    created_at: DateTime<Utc>,
}

impl From<CategoryRow> for InventoryCategoryDto {
    fn from(row: CategoryRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            parent_id: row.parent_id,
            depreciation_rate_percent: bps_to_percent(row.depreciation_rate_bps),
            created_at: row.created_at,
        }
    }
}

pub(in crate::modules::reference_data) async fn list(
    pool: &PgPool,
    search: Option<&str>,
) -> Result<Vec<InventoryCategoryDto>, AppError> {
    let pattern = ilike_pattern(search);
    let rows: Vec<CategoryRow> = sqlx::query_as(
        "SELECT id, code, name, parent_id, depreciation_rate_bps, created_at
         FROM inventory_categories
         WHERE ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')
         ORDER BY name ASC, id ASC",
    )
    .bind(pattern)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(InventoryCategoryDto::from).collect())
}

pub(in crate::modules::reference_data) async fn exists(
    pool: &PgPool,
    id: Uuid,
) -> Result<bool, AppError> {
    let found: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM inventory_categories WHERE id = $1)")
            .bind(id)
            .fetch_one(pool)
            .await?;
    Ok(found)
}

pub(in crate::modules::reference_data) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
    parent_id: Option<Uuid>,
    depreciation_rate_bps: i16,
) -> Result<InventoryCategoryDto, AppError> {
    let row: CategoryRow = sqlx::query_as(
        "INSERT INTO inventory_categories (code, name, parent_id, depreciation_rate_bps)
         VALUES ($1, $2, $3, $4)
         RETURNING id, code, name, parent_id, depreciation_rate_bps, created_at",
    )
    .bind(code)
    .bind(name)
    .bind(parent_id)
    .bind(depreciation_rate_bps)
    .fetch_one(pool)
    .await?;
    Ok(InventoryCategoryDto::from(row))
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    code: Option<&str>,
    name: Option<&str>,
    parent_id: &PatchField<Uuid>,
    depreciation_rate_bps: Option<i16>,
) -> Result<InventoryCategoryDto, AppError> {
    let row: Option<CategoryRow> = sqlx::query_as(
        "UPDATE inventory_categories
         SET code = COALESCE($2, code),
             name = COALESCE($3, name),
             parent_id = CASE WHEN $4 THEN $5 ELSE parent_id END,
             depreciation_rate_bps = COALESCE($6, depreciation_rate_bps)
         WHERE id = $1
         RETURNING id, code, name, parent_id, depreciation_rate_bps, created_at",
    )
    .bind(id)
    .bind(code)
    .bind(name)
    .bind(parent_id.is_changed())
    .bind(parent_id.value().copied())
    .bind(depreciation_rate_bps)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Kategori inventaris tidak ditemukan"))?;
    Ok(InventoryCategoryDto::from(row))
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query("DELETE FROM inventory_categories WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(map_pg_delete_err)?
        .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Kategori inventaris tidak ditemukan"));
    }
    Ok(())
}
