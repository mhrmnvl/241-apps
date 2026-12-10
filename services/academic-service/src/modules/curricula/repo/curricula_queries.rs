use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::curricula::domain::{
    CurriculumAcademicYearRefDto, CurriculumCountDto, CurriculumDetailDto, CurriculumDto,
    CurriculumSubjectRefDto, CurriculumSubjectSummaryDto,
};

#[derive(FromRow)]
struct CurriculumRow {
    id: Uuid,
    academic_year_id: Uuid,
    name: String,
    is_active: bool,
    academic_year_name: String,
    academic_year_is_active: bool,
    grade_academic_years_count: i64,
}

#[derive(FromRow)]
struct CurriculumSubjectSummaryRow {
    id: Uuid,
    curriculum_id: Uuid,
    subject_id: Uuid,
    hours_per_week: i32,
    passing_score: i32,
    subject_code: Option<String>,
    subject_name: String,
}

impl From<CurriculumRow> for CurriculumDto {
    fn from(row: CurriculumRow) -> Self {
        Self {
            id: row.id,
            academic_year_id: row.academic_year_id,
            name: row.name,
            is_active: row.is_active,
            academic_year: CurriculumAcademicYearRefDto {
                id: row.academic_year_id,
                name: row.academic_year_name,
                is_active: row.academic_year_is_active,
            },
            count: CurriculumCountDto {
                grade_academic_years: row.grade_academic_years_count,
            },
        }
    }
}

impl From<CurriculumSubjectSummaryRow> for CurriculumSubjectSummaryDto {
    fn from(row: CurriculumSubjectSummaryRow) -> Self {
        Self {
            id: row.id,
            curriculum_id: row.curriculum_id,
            subject_id: row.subject_id,
            hours_per_week: row.hours_per_week,
            passing_score: row.passing_score,
            subject: CurriculumSubjectRefDto {
                id: row.subject_id,
                code: row.subject_code,
                name: row.subject_name,
            },
        }
    }
}

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(crate) async fn academic_year_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM academic_years WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn has_duplicate_name(
    pool: &PgPool,
    academic_year_id: Uuid,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM curricula
         WHERE academic_year_id = $1 AND LOWER(name) = LOWER($2)
           AND deleted_at IS NULL AND ($3::uuid IS NULL OR id <> $3))",
    )
    .bind(academic_year_id)
    .bind(name)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<(Vec<CurriculumDto>, i64), AppError> {
    let pattern = search_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM curricula c
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.deleted_at IS NULL AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR c.academic_year_id = $1)
           AND ($2::text IS NULL OR c.name ILIKE $2)
           AND ($3::bool IS NULL OR c.is_active = $3)",
    )
    .bind(academic_year_id)
    .bind(&pattern)
    .bind(is_active)
    .fetch_one(pool)
    .await?;
    let rows: Vec<CurriculumRow> = sqlx::query_as(
        "SELECT c.id, c.academic_year_id, c.name, c.is_active,
                ay.name AS academic_year_name, ay.is_active AS academic_year_is_active,
                (SELECT COUNT(*) FROM grade_academic_years gay
                 JOIN grades g ON g.id = gay.grade_id
                 WHERE gay.curriculum_id = c.id AND g.deleted_at IS NULL) AS grade_academic_years_count
         FROM curricula c
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.deleted_at IS NULL AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR c.academic_year_id = $1)
           AND ($2::text IS NULL OR c.name ILIKE $2)
           AND ($3::bool IS NULL OR c.is_active = $3)
         ORDER BY ay.name DESC, c.name ASC, c.id ASC LIMIT $4 OFFSET $5",
    )
    .bind(academic_year_id)
    .bind(&pattern)
    .bind(is_active)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;
    Ok((rows.into_iter().map(CurriculumDto::from).collect(), total))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<CurriculumDto, AppError> {
    let row: Option<CurriculumRow> = sqlx::query_as(
        "SELECT c.id, c.academic_year_id, c.name, c.is_active,
                ay.name AS academic_year_name, ay.is_active AS academic_year_is_active,
                (SELECT COUNT(*) FROM grade_academic_years gay
                 JOIN grades g ON g.id = gay.grade_id
                 WHERE gay.curriculum_id = c.id AND g.deleted_at IS NULL) AS grade_academic_years_count
         FROM curricula c
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.id = $1 AND c.deleted_at IS NULL AND ay.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(CurriculumDto::from)
        .ok_or_else(|| AppError::not_found("Kurikulum tidak ditemukan"))
}

pub(crate) async fn find_detail_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<CurriculumDetailDto, AppError> {
    let base = find_by_id(pool, id).await?;
    let rows: Vec<CurriculumSubjectSummaryRow> = sqlx::query_as(
        "SELECT cs.id, cs.curriculum_id, cs.subject_id, cs.hours_per_week, cs.passing_score,
                s.code AS subject_code, s.name AS subject_name
         FROM curriculum_subjects cs
         JOIN subjects s ON s.id = cs.subject_id
         WHERE cs.curriculum_id = $1 AND cs.deleted_at IS NULL AND s.deleted_at IS NULL
         ORDER BY s.name ASC, cs.id ASC",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(CurriculumDetailDto {
        id: base.id,
        academic_year_id: base.academic_year_id,
        name: base.name,
        is_active: base.is_active,
        academic_year: base.academic_year,
        count: base.count,
        curriculum_subjects: rows
            .into_iter()
            .map(CurriculumSubjectSummaryDto::from)
            .collect(),
    })
}
