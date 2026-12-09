use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::grades::domain::{
    AssignCurriculumInput, GradeAcademicYearCurriculumRefDto, GradeAcademicYearDto,
    GradeAcademicYearGradeRefDto, GradeAcademicYearYearRefDto,
};

#[derive(FromRow)]
struct GradeAcademicYearRow {
    id: Uuid,
    grade_id: Uuid,
    academic_year_id: Uuid,
    curriculum_id: Uuid,
    grade_level: i32,
    grade_name: String,
    grade_is_active: bool,
    academic_year_name: String,
    academic_year_is_active: bool,
    curriculum_name: String,
}

impl From<GradeAcademicYearRow> for GradeAcademicYearDto {
    fn from(row: GradeAcademicYearRow) -> Self {
        Self {
            id: row.id,
            grade_id: row.grade_id,
            academic_year_id: row.academic_year_id,
            curriculum_id: row.curriculum_id,
            grade: GradeAcademicYearGradeRefDto {
                id: row.grade_id,
                level: row.grade_level,
                name: row.grade_name,
                is_active: row.grade_is_active,
            },
            academic_year: GradeAcademicYearYearRefDto {
                id: row.academic_year_id,
                name: row.academic_year_name,
                is_active: row.academic_year_is_active,
            },
            curricula: GradeAcademicYearCurriculumRefDto {
                id: row.curriculum_id,
                name: row.curriculum_name,
            },
        }
    }
}

pub(crate) async fn list_all(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<GradeAcademicYearDto>, AppError> {
    let rows: Vec<GradeAcademicYearRow> = sqlx::query_as(
        "SELECT gay.id,
                gay.grade_id,
                gay.academic_year_id,
                gay.curriculum_id,
                g.level AS grade_level,
                g.name AS grade_name,
                g.is_active AS grade_is_active,
                ay.name AS academic_year_name,
                ay.is_active AS academic_year_is_active,
                c.name AS curriculum_name
         FROM grade_academic_years gay
         JOIN grades g ON g.id = gay.grade_id
         JOIN academic_years ay ON ay.id = gay.academic_year_id
         JOIN curricula c ON c.id = gay.curriculum_id
         WHERE g.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND ($1::uuid IS NULL OR gay.academic_year_id = $1)
         ORDER BY g.level ASC, gay.id ASC",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(GradeAcademicYearDto::from).collect())
}

pub(crate) async fn grade_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM grades WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn academic_year_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM academic_years WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn find_curriculum_academic_year_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let year_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT academic_year_id FROM curricula WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(year_id)
}

pub(crate) async fn upsert(
    pool: &PgPool,
    input: &AssignCurriculumInput,
) -> Result<GradeAcademicYearDto, AppError> {
    let row: GradeAcademicYearRow = sqlx::query_as(
        "WITH upserted AS (
             INSERT INTO grade_academic_years (grade_id, academic_year_id, curriculum_id)
             VALUES ($1, $2, $3)
             ON CONFLICT (grade_id, academic_year_id)
             DO UPDATE SET curriculum_id = EXCLUDED.curriculum_id
             RETURNING id, grade_id, academic_year_id, curriculum_id
         )
         SELECT u.id,
                u.grade_id,
                u.academic_year_id,
                u.curriculum_id,
                g.level AS grade_level,
                g.name AS grade_name,
                g.is_active AS grade_is_active,
                ay.name AS academic_year_name,
                ay.is_active AS academic_year_is_active,
                c.name AS curriculum_name
         FROM upserted u
         JOIN grades g ON g.id = u.grade_id
         JOIN academic_years ay ON ay.id = u.academic_year_id
         JOIN curricula c ON c.id = u.curriculum_id",
    )
    .bind(input.grade_id)
    .bind(input.academic_year_id)
    .bind(input.curriculum_id)
    .fetch_one(pool)
    .await?;
    Ok(GradeAcademicYearDto::from(row))
}

pub(crate) async fn hard_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query("DELETE FROM grade_academic_years WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found(
            "Pemetaan kurikulum tingkat tidak ditemukan",
        ));
    }
    Ok(())
}
