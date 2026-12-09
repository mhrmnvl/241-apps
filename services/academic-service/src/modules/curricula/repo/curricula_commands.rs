use platform_core::error::AppError;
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
    let updated_id = updated.ok_or_else(|| AppError::not_found("Kurikulum tidak ditemukan"))?;
    curricula_queries::find_by_id(pool, updated_id).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE curricula SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if deleted.is_none() {
        return Err(AppError::not_found("Kurikulum tidak ditemukan"));
    }
    Ok(())
}
