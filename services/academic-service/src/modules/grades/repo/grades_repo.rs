use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use service_kit::sql::contains_pattern;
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

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<GradeDto, AppError> {
    let row: Option<GradeRow> = sqlx::query_as(
        "SELECT id, level, name, is_active FROM grades WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("GRADE_NOT_FOUND"))?;
    Ok(GradeDto::from(row))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<(Vec<GradeDto>, i64), AppError> {
    let pattern = contains_pattern(search);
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
    let row = row.ok_or_else(|| AppError::not_found("GRADE_NOT_FOUND"))?;
    Ok(GradeDto::from(row))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM grades WHERE id=$1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("GRADE_NOT_FOUND"))?;
    let dependent: Option<String> = sqlx::query_scalar(
        "SELECT CASE
            WHEN EXISTS (SELECT 1 FROM classrooms WHERE grade_id=$1 AND deleted_at IS NULL) THEN 'CLASSROOMS'
            WHEN EXISTS (SELECT 1 FROM grade_academic_years WHERE grade_id=$1) THEN 'GRADE_ACADEMIC_YEARS'
            WHEN EXISTS (SELECT 1 FROM grade_subject_layouts WHERE grade_id=$1) THEN 'GRADE_SUBJECT_LAYOUTS'
         END",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(reason) = dependent {
        return Err(AppError::conflict("GRADE_NOT_DELETABLE").with("dependent", &reason));
    }
    sqlx::query("UPDATE grades SET deleted_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
