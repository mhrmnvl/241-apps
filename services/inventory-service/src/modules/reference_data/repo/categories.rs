use platform_core::error::AppError;
use platform_core::patch::PatchField;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

use super::map_pg_delete_err;
use crate::modules::reference_data::domain::{InventoryCategoryDto, bps_to_percent};

#[derive(FromRow)]
struct CategoryRow {
    id: Uuid,
    code: String,
    name: String,
    parent_id: Option<Uuid>,
    depreciation_rate_bps: i16,
    created_at: jiff_sqlx::Timestamp,
}

impl From<CategoryRow> for InventoryCategoryDto {
    fn from(row: CategoryRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            parent_id: row.parent_id,
            depreciation_rate_percent: bps_to_percent(row.depreciation_rate_bps),
            created_at: row.created_at.to_jiff(),
        }
    }
}

pub(in crate::modules::reference_data) async fn list<'e, E: PgExecutor<'e>>(
    executor: E,
    search: Option<&str>,
) -> Result<Vec<InventoryCategoryDto>, AppError> {
    let pattern = contains_pattern(search);
    let rows: Vec<CategoryRow> = sqlx::query_as(
        "SELECT id, code, name, parent_id, depreciation_rate_bps, created_at
         FROM inventory_categories
         WHERE ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')
         ORDER BY name ASC, id ASC",
    )
    .bind(pattern)
    .fetch_all(executor)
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

async fn is_ancestor(
    tx: &mut PgConnection,
    candidate_ancestor: Uuid,
    node_id: Uuid,
) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "WITH RECURSIVE ancestors(id, parent_id, path, depth) AS (
             SELECT id, parent_id, ARRAY[id], 1
             FROM inventory_categories
             WHERE id = $1
             UNION ALL
             SELECT c.id, c.parent_id, a.path || c.id, a.depth + 1
             FROM inventory_categories c
             JOIN ancestors a ON c.id = a.parent_id
             WHERE NOT (c.id = ANY(a.path)) AND a.depth < 1000
         )
         SELECT EXISTS(SELECT 1 FROM ancestors WHERE id = $2)",
    )
    .bind(node_id)
    .bind(candidate_ancestor)
    .fetch_one(tx)
    .await?;
    Ok(found)
}

async fn validate_parent_in_tx(
    tx: &mut PgConnection,
    id: Uuid,
    target_parent_id: Uuid,
) -> Result<(), AppError> {
    if target_parent_id == id {
        let exists: Option<(Uuid,)> =
            sqlx::query_as("SELECT id FROM inventory_categories WHERE id = $1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        if exists.is_none() {
            return Err(AppError::not_found("Kategori inventaris tidak ditemukan"));
        }
        return Err(AppError::bad_request_code(
            "CATEGORY_CYCLE",
            "Kategori tidak boleh menjadi induk dirinya sendiri",
        ));
    }
    let locked: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM inventory_categories WHERE id = ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(&[id, target_parent_id][..])
    .fetch_all(&mut *tx)
    .await?;
    if !locked.iter().any(|(row_id,)| *row_id == id) {
        return Err(AppError::not_found("Kategori inventaris tidak ditemukan"));
    }
    if !locked.iter().any(|(row_id,)| *row_id == target_parent_id) {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Kategori induk tidak ditemukan",
        ));
    }
    if is_ancestor(tx, id, target_parent_id).await? {
        return Err(AppError::bad_request_code(
            "CATEGORY_CYCLE",
            "Kategori induk akan membentuk siklus hirarki",
        ));
    }
    Ok(())
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    code: Option<&str>,
    name: Option<&str>,
    parent_id: &PatchField<Uuid>,
    depreciation_rate_bps: Option<i16>,
) -> Result<InventoryCategoryDto, AppError> {
    let mut tx = pool.begin().await?;
    if let PatchField::Set(target_parent_id) = *parent_id {
        validate_parent_in_tx(&mut tx, id, target_parent_id).await?;
    }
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
    .fetch_optional(&mut *tx)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Kategori inventaris tidak ditemukan"))?;
    tx.commit().await?;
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
