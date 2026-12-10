use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::curricula::domain::{
    CurriculumRefDto, CurriculumSubjectDto, CurriculumSubjectRefDto,
};

#[derive(FromRow)]
struct CurriculumSubjectRow {
    id: Uuid,
    curriculum_id: Uuid,
    subject_id: Uuid,
    hours_per_week: i32,
    passing_score: i32,
    curriculum_academic_year_id: Uuid,
    curriculum_name: String,
    curriculum_is_active: bool,
    subject_code: Option<String>,
    subject_name: String,
}

impl From<CurriculumSubjectRow> for CurriculumSubjectDto {
    fn from(row: CurriculumSubjectRow) -> Self {
        Self {
            id: row.id,
            curriculum_id: row.curriculum_id,
            subject_id: row.subject_id,
            hours_per_week: row.hours_per_week,
            passing_score: row.passing_score,
            curriculum: CurriculumRefDto {
                id: row.curriculum_id,
                academic_year_id: row.curriculum_academic_year_id,
                name: row.curriculum_name,
                is_active: row.curriculum_is_active,
            },
            subject: CurriculumSubjectRefDto {
                id: row.subject_id,
                code: row.subject_code,
                name: row.subject_name,
            },
        }
    }
}

pub(crate) async fn curriculum_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM curricula WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn subject_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM subjects WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn has_active_duplicate(
    pool: &PgPool,
    curriculum_id: Uuid,
    subject_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM curriculum_subjects
         WHERE curriculum_id = $1 AND subject_id = $2
           AND deleted_at IS NULL AND ($3::uuid IS NULL OR id <> $3))",
    )
    .bind(curriculum_id)
    .bind(subject_id)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn find_soft_deleted_id(
    pool: &PgPool,
    curriculum_id: Uuid,
    subject_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM curriculum_subjects
         WHERE curriculum_id = $1 AND subject_id = $2 AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1",
    )
    .bind(curriculum_id)
    .bind(subject_id)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    curriculum_id: Option<Uuid>,
    subject_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<CurriculumSubjectDto>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM curriculum_subjects cs
         JOIN curricula c ON c.id = cs.curriculum_id
         JOIN subjects s ON s.id = cs.subject_id
         WHERE cs.deleted_at IS NULL AND c.deleted_at IS NULL AND s.deleted_at IS NULL
           AND ($1::uuid IS NULL OR cs.curriculum_id = $1)
           AND ($2::uuid IS NULL OR cs.subject_id = $2)",
    )
    .bind(curriculum_id)
    .bind(subject_id)
    .fetch_one(pool)
    .await?;
    let rows: Vec<CurriculumSubjectRow> = sqlx::query_as(
        "SELECT cs.id, cs.curriculum_id, cs.subject_id, cs.hours_per_week, cs.passing_score,
                c.academic_year_id AS curriculum_academic_year_id,
                c.name AS curriculum_name, c.is_active AS curriculum_is_active,
                s.code AS subject_code, s.name AS subject_name
         FROM curriculum_subjects cs
         JOIN curricula c ON c.id = cs.curriculum_id
         JOIN subjects s ON s.id = cs.subject_id
         WHERE cs.deleted_at IS NULL AND c.deleted_at IS NULL AND s.deleted_at IS NULL
           AND ($1::uuid IS NULL OR cs.curriculum_id = $1)
           AND ($2::uuid IS NULL OR cs.subject_id = $2)
         ORDER BY s.name ASC, cs.id ASC LIMIT $3 OFFSET $4",
    )
    .bind(curriculum_id)
    .bind(subject_id)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;
    Ok((
        rows.into_iter().map(CurriculumSubjectDto::from).collect(),
        total,
    ))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<CurriculumSubjectDto, AppError> {
    let row: Option<CurriculumSubjectRow> = sqlx::query_as(
        "SELECT cs.id, cs.curriculum_id, cs.subject_id, cs.hours_per_week, cs.passing_score,
                c.academic_year_id AS curriculum_academic_year_id,
                c.name AS curriculum_name, c.is_active AS curriculum_is_active,
                s.code AS subject_code, s.name AS subject_name
         FROM curriculum_subjects cs
         JOIN curricula c ON c.id = cs.curriculum_id
         JOIN subjects s ON s.id = cs.subject_id
         WHERE cs.id = $1 AND cs.deleted_at IS NULL
           AND c.deleted_at IS NULL AND s.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(CurriculumSubjectDto::from)
        .ok_or_else(|| AppError::not_found("Mata pelajaran kurikulum tidak ditemukan"))
}
