use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::grades::domain::{
    CreateGradeInput, GradeDto, GradeSummaryDto, UpdateGradeInput,
};

#[derive(FromRow)]
struct GradeRow {
    id: Uuid,
    level: i32,
    name: String,
    is_active: bool,
}

impl From<GradeRow> for GradeDto {
    fn from(row: GradeRow) -> Self {
        Self {
            id: row.id,
            level: row.level,
            name: row.name,
            is_active: row.is_active,
        }
    }
}

#[derive(FromRow)]
struct GradeSummaryRow {
    id: Uuid,
    level: i32,
    name: String,
}

impl From<GradeSummaryRow> for GradeSummaryDto {
    fn from(row: GradeSummaryRow) -> Self {
        Self {
            id: row.id,
            level: row.level,
            name: row.name,
        }
    }
}

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<GradeDto, AppError> {
    let row: Option<GradeRow> = sqlx::query_as(
        "SELECT id, level, name, is_active FROM grades WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Tingkat tidak ditemukan"))?;
    Ok(GradeDto::from(row))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<(Vec<GradeDto>, i64), AppError> {
    let pattern = search_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM grades
         WHERE deleted_at IS NULL
           AND ($1::bool IS NULL OR is_active = $1)
           AND ($2::text IS NULL OR name ILIKE $2)",
    )
    .bind(is_active)
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let rows: Vec<GradeRow> = sqlx::query_as(
        "SELECT id, level, name, is_active
         FROM grades
         WHERE deleted_at IS NULL
           AND ($1::bool IS NULL OR is_active = $1)
           AND ($2::text IS NULL OR name ILIKE $2)
         ORDER BY level ASC, id ASC
         LIMIT $3 OFFSET $4",
    )
    .bind(is_active)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;

    Ok((rows.into_iter().map(GradeDto::from).collect(), total))
}

pub(crate) async fn list_active_summaries(pool: &PgPool) -> Result<Vec<GradeSummaryDto>, AppError> {
    let rows: Vec<GradeSummaryRow> = sqlx::query_as(
        "SELECT id, level, name
         FROM grades
         WHERE is_active = true AND deleted_at IS NULL
         ORDER BY level ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(GradeSummaryDto::from).collect())
}

pub(crate) async fn list_active_levels(pool: &PgPool) -> Result<Vec<i32>, AppError> {
    let levels: Vec<i32> = sqlx::query_scalar(
        "SELECT DISTINCT level
         FROM grades
         WHERE is_active = true AND deleted_at IS NULL
         ORDER BY level ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(levels)
}

pub(crate) async fn list_summaries_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<GradeSummaryDto>, AppError> {
    let rows: Vec<GradeSummaryRow> = sqlx::query_as(
        "SELECT id, level, name
         FROM grades
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY level ASC, id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(GradeSummaryDto::from).collect())
}

pub(crate) async fn find_summary_by_level(
    pool: &PgPool,
    level: i32,
) -> Result<Option<GradeSummaryDto>, AppError> {
    let row: Option<GradeSummaryRow> = sqlx::query_as(
        "SELECT id, level, name
         FROM grades
         WHERE level = $1 AND deleted_at IS NULL
         LIMIT 1",
    )
    .bind(level)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(GradeSummaryDto::from))
}

pub(crate) async fn insert(pool: &PgPool, input: &CreateGradeInput) -> Result<GradeDto, AppError> {
    let row: GradeRow = sqlx::query_as(
        "INSERT INTO grades (level, name, is_active)
         VALUES ($1, $2, $3)
         RETURNING id, level, name, is_active",
    )
    .bind(input.level)
    .bind(&input.name)
    .bind(input.is_active.unwrap_or(true))
    .fetch_one(pool)
    .await?;
    Ok(GradeDto::from(row))
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateGradeInput,
) -> Result<GradeDto, AppError> {
    let row: Option<GradeRow> = sqlx::query_as(
        "UPDATE grades
         SET level = COALESCE($2, level),
             name = COALESCE($3, name),
             is_active = COALESCE($4, is_active)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, level, name, is_active",
    )
    .bind(id)
    .bind(input.level)
    .bind(&input.name)
    .bind(input.is_active)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Tingkat tidak ditemukan"))?;
    Ok(GradeDto::from(row))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected =
        sqlx::query("UPDATE grades SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .execute(pool)
            .await?
            .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Tingkat tidak ditemukan"));
    }
    Ok(())
}
