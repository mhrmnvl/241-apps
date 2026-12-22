use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::PositionCategoryDto;

#[derive(FromRow)]
struct PositionCategoryRow {
    id: Uuid,
    code: String,
    name: String,
}

impl From<PositionCategoryRow> for PositionCategoryDto {
    fn from(row: PositionCategoryRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
        }
    }
}

fn map_insert_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict(
            "POSITION_CATEGORY_CODE_EXISTS",
            "Kode kategori jabatan sudah digunakan",
        );
    }
    AppError::from(err)
}

pub(super) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<PositionCategoryDto>, i64), AppError> {
    let pattern = contains_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM position_categories
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')",
    )
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let rows: Vec<PositionCategoryRow> = sqlx::query_as(
        "SELECT id, code, name
         FROM position_categories
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR code ILIKE $1 ESCAPE '\\' OR name ILIKE $1 ESCAPE '\\')
         ORDER BY code ASC, id ASC
         LIMIT $2 OFFSET $3",
    )
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;

    Ok((
        rows.into_iter().map(PositionCategoryDto::from).collect(),
        total,
    ))
}

pub(super) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<PositionCategoryDto, AppError> {
    let row: Option<PositionCategoryRow> = sqlx::query_as(
        "SELECT id, code, name
         FROM position_categories
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    row.map(PositionCategoryDto::from)
        .ok_or_else(|| AppError::not_found("Kategori jabatan tidak ditemukan"))
}

pub(super) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
) -> Result<PositionCategoryDto, AppError> {
    let row: PositionCategoryRow = sqlx::query_as(
        "INSERT INTO position_categories (code, name)
         VALUES ($1, $2)
         RETURNING id, code, name",
    )
    .bind(code)
    .bind(name)
    .fetch_one(pool)
    .await
    .map_err(map_insert_error)?;

    Ok(PositionCategoryDto::from(row))
}

pub(super) async fn update_name(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
) -> Result<PositionCategoryDto, AppError> {
    let row: Option<PositionCategoryRow> = sqlx::query_as(
        "UPDATE position_categories
         SET name = COALESCE($2, name)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, code, name",
    )
    .bind(id)
    .bind(name)
    .fetch_optional(pool)
    .await?;

    row.map(PositionCategoryDto::from)
        .ok_or_else(|| AppError::not_found("Kategori jabatan tidak ditemukan"))
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id
         FROM position_categories
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;

    if locked.is_none() {
        return Err(AppError::not_found("Kategori jabatan tidak ditemukan"));
    }

    let in_use: bool = sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM positions
             WHERE category_id = $1 AND deleted_at IS NULL
         )",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;

    if in_use {
        return Err(AppError::conflict(
            "POSITION_CATEGORY_IN_USE",
            "Kategori jabatan masih digunakan oleh jabatan aktif",
        ));
    }

    sqlx::query("UPDATE position_categories SET deleted_at = now() WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
