use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::curricula_queries;
use crate::modules::curricula::domain::{
    CurriculumDto, ValidatedCreateCurriculum, ValidatedUpdateCurriculum,
};

pub(crate) async fn insert(
    pool: &PgPool,
    input: &ValidatedCreateCurriculum,
) -> Result<CurriculumDto, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO curricula (academic_year_id, name, is_active) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(input.academic_year_id)
    .bind(&input.name)
    .bind(input.is_active)
    .fetch_one(pool)
    .await?;
    curricula_queries::find_by_id(pool, id).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateCurriculum,
) -> Result<CurriculumDto, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE curricula
         SET academic_year_id = COALESCE($2, academic_year_id),
             name = COALESCE($3, name),
             is_active = COALESCE($4, is_active)
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(input.academic_year_id)
    .bind(&input.name)
    .bind(input.is_active)
    .fetch_optional(pool)
    .await?;
    let updated_id = updated.ok_or_else(|| AppError::not_found("CURRICULUM_NOT_FOUND"))?;
    curricula_queries::find_by_id(pool, updated_id).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM curricula WHERE id=$1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("CURRICULUM_NOT_FOUND"))?;
    let dependent: Option<String> = sqlx::query_scalar(
        "SELECT CASE
            WHEN EXISTS (SELECT 1 FROM grade_academic_years WHERE curriculum_id=$1) THEN 'GRADE_ACADEMIC_YEARS'
            WHEN EXISTS (SELECT 1 FROM curriculum_subjects WHERE curriculum_id=$1 AND deleted_at IS NULL) THEN 'CURRICULUM_SUBJECTS'
         END",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(reason) = dependent {
        return Err(AppError::conflict("CURRICULUM_NOT_DELETABLE").with("dependent", &reason));
    }
    sqlx::query("UPDATE curricula SET deleted_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
