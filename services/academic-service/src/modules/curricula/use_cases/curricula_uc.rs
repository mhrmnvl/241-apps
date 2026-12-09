use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::curricula::domain::{
    CreateCurriculumInput, CurriculumDetailDto, CurriculumDto, PagedCurricula,
    UpdateCurriculumInput,
};
use crate::modules::curricula::repo::{curricula_commands, curricula_queries};
use crate::shared::active_period::resolve_active_academic_year_id;

pub(crate) async fn list_paged(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<PagedCurricula, AppError> {
    let resolved_year_id = match academic_year_id {
        Some(id) => Some(id),
        None => resolve_active_academic_year_id(pool).await?,
    };
    let (items, total) =
        curricula_queries::list_paged(pool, resolved_year_id, search, is_active, page).await?;
    Ok(PagedCurricula { items, total })
}

pub(crate) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<CurriculumDetailDto, AppError> {
    curricula_queries::find_detail_by_id(pool, id).await
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateCurriculumInput,
) -> Result<CurriculumDto, AppError> {
    let validated = input.validate()?;
    if !curricula_queries::academic_year_exists(pool, validated.academic_year_id).await? {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }
    if curricula_queries::has_duplicate_name(
        pool,
        validated.academic_year_id,
        &validated.name,
        None,
    )
    .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Nama kurikulum sudah digunakan pada tahun ajaran ini",
        ));
    }
    curricula_commands::insert(pool, &validated).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateCurriculumInput,
) -> Result<CurriculumDto, AppError> {
    let validated = input.validate()?;
    let current = curricula_queries::find_by_id(pool, id).await?;
    if let Some(year_id) = validated.academic_year_id
        && year_id != current.academic_year_id
        && !curricula_queries::academic_year_exists(pool, year_id).await?
    {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }
    let effective_year_id = validated
        .academic_year_id
        .unwrap_or(current.academic_year_id);
    let effective_name = validated.name.as_deref().unwrap_or(&current.name);
    if curricula_queries::has_duplicate_name(pool, effective_year_id, effective_name, Some(id))
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Nama kurikulum sudah digunakan pada tahun ajaran ini",
        ));
    }
    curricula_commands::update(pool, id, &validated).await
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    curricula_commands::soft_delete(pool, id).await
}
