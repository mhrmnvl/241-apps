use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::subjects_queries;
use crate::modules::curricula::domain::{
    CurriculumSubjectDto, ValidatedCreateCurriculumSubject, ValidatedUpdateCurriculumSubject,
};

pub(crate) async fn insert(
    pool: &PgPool,
    input: ValidatedCreateCurriculumSubject,
) -> Result<CurriculumSubjectDto, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO curriculum_subjects (curriculum_id, subject_id, hours_per_week, passing_score)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(input.curriculum_id)
    .bind(input.subject_id)
    .bind(input.hours_per_week)
    .bind(input.passing_score)
    .fetch_one(pool)
    .await?;
    subjects_queries::find_by_id(pool, id).await
}

pub(crate) async fn restore(
    pool: &PgPool,
    id: Uuid,
    hours_per_week: i32,
    passing_score: i32,
) -> Result<CurriculumSubjectDto, AppError> {
    let restored: Option<Uuid> = sqlx::query_scalar(
        "UPDATE curriculum_subjects
         SET deleted_at = NULL, hours_per_week = $2, passing_score = $3
         WHERE id = $1 AND deleted_at IS NOT NULL RETURNING id",
    )
    .bind(id)
    .bind(hours_per_week)
    .bind(passing_score)
    .fetch_optional(pool)
    .await?;
    let restored_id =
        restored.ok_or_else(|| AppError::not_found("Mata pelajaran kurikulum tidak ditemukan"))?;
    subjects_queries::find_by_id(pool, restored_id).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: ValidatedUpdateCurriculumSubject,
) -> Result<CurriculumSubjectDto, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE curriculum_subjects
         SET curriculum_id = COALESCE($2, curriculum_id),
             subject_id = COALESCE($3, subject_id),
             hours_per_week = COALESCE($4, hours_per_week),
             passing_score = COALESCE($5, passing_score)
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(input.curriculum_id)
    .bind(input.subject_id)
    .bind(input.hours_per_week)
    .bind(input.passing_score)
    .fetch_optional(pool)
    .await?;
    let updated_id =
        updated.ok_or_else(|| AppError::not_found("Mata pelajaran kurikulum tidak ditemukan"))?;
    subjects_queries::find_by_id(pool, updated_id).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE curriculum_subjects SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if deleted.is_none() {
        return Err(AppError::not_found(
            "Mata pelajaran kurikulum tidak ditemukan",
        ));
    }
    Ok(())
}
