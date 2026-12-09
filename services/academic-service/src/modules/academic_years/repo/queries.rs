use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::{AcademicYearRow, AcademicYearSummaryRow};
use crate::modules::academic_years::domain::{AcademicYearDto, AcademicYearSummaryDto};

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<AcademicYearDto, AppError> {
    let row: Option<AcademicYearRow> = sqlx::query_as(
        "SELECT id, name, start_year, is_active
         FROM academic_years
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Tahun ajaran tidak ditemukan"))?;
    Ok(AcademicYearDto::from(row))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<AcademicYearDto>, i64), AppError> {
    let pattern = search_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM academic_years
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR name ILIKE $1)",
    )
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let rows: Vec<AcademicYearRow> = sqlx::query_as(
        "SELECT id, name, start_year, is_active
         FROM academic_years
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR name ILIKE $1)
         ORDER BY name ASC, id ASC
         LIMIT $2 OFFSET $3",
    )
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;

    Ok((rows.into_iter().map(AcademicYearDto::from).collect(), total))
}

pub(crate) async fn find_active_summary(
    pool: &PgPool,
) -> Result<Option<AcademicYearSummaryDto>, AppError> {
    let row: Option<AcademicYearSummaryRow> = sqlx::query_as(
        "SELECT id, name
         FROM academic_years
         WHERE is_active = true AND deleted_at IS NULL
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(row.map(AcademicYearSummaryDto::from))
}

pub(crate) async fn list_all_summaries(
    pool: &PgPool,
) -> Result<Vec<AcademicYearSummaryDto>, AppError> {
    let rows: Vec<AcademicYearSummaryRow> = sqlx::query_as(
        "SELECT id, name
         FROM academic_years
         WHERE deleted_at IS NULL
         ORDER BY start_year DESC, name ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(AcademicYearSummaryDto::from).collect())
}

pub(crate) async fn list_summaries_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<AcademicYearSummaryDto>, AppError> {
    let rows: Vec<AcademicYearSummaryRow> = sqlx::query_as(
        "SELECT id, name
         FROM academic_years
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY start_year DESC, name ASC, id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(AcademicYearSummaryDto::from).collect())
}

pub(crate) async fn find_summary_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AcademicYearSummaryDto>, AppError> {
    let row: Option<AcademicYearSummaryRow> = sqlx::query_as(
        "SELECT id, name
         FROM academic_years
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(AcademicYearSummaryDto::from))
}

pub(crate) async fn has_other_active_year(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
             FROM academic_years
             WHERE is_active = true AND id <> $1 AND deleted_at IS NULL
         )",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn has_active_teaching_assignments(
    pool: &PgPool,
    year_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
             FROM teaching_assignments ta
             JOIN semesters s ON s.id = ta.semester_id
             WHERE s.academic_year_id = $1 AND ta.deleted_at IS NULL
         )",
    )
    .bind(year_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn list_semester_ids(pool: &PgPool, year_id: Uuid) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM semesters WHERE academic_year_id = $1 AND deleted_at IS NULL",
    )
    .bind(year_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}
