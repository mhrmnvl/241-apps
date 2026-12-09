use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreatePositionInput, ListPositionsFilter, PositionDto, UpdatePositionInput, validate_name,
};
use super::repo;

pub(super) struct PositionPage {
    pub items: Vec<PositionDto>,
    pub total: i64,
}

pub(super) async fn list(
    pool: &PgPool,
    filter: &ListPositionsFilter,
    page: NormalizedPagination,
) -> Result<PositionPage, AppError> {
    let (items, total) = repo::list_paged(pool, filter, page).await?;
    Ok(PositionPage { items, total })
}

pub(super) async fn get(pool: &PgPool, id: Uuid) -> Result<PositionDto, AppError> {
    repo::find_by_id(pool, id).await
}

pub(super) async fn create(
    pool: &PgPool,
    input: CreatePositionInput,
) -> Result<PositionDto, AppError> {
    let name = validate_name(&input.name)?;
    if !repo::category_exists_active(pool, input.category_id).await? {
        return Err(AppError::not_found("Kategori jabatan tidak ditemukan"));
    }
    let is_active = input.is_active.unwrap_or(true);
    repo::insert(pool, &name, input.category_id, is_active).await
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdatePositionInput,
) -> Result<PositionDto, AppError> {
    let name = input.name.as_deref().map(validate_name).transpose()?;
    if let Some(category_id) = input.category_id
        && !repo::category_exists_active(pool, category_id).await?
    {
        return Err(AppError::not_found("Kategori jabatan tidak ditemukan"));
    }
    repo::update(
        pool,
        id,
        name.as_deref(),
        input.category_id,
        input.is_active,
    )
    .await
}

pub(super) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    repo::soft_delete(pool, id).await
}
