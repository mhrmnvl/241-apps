use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreatePositionCategoryInput, PositionCategoryDto, UpdatePositionCategoryInput, validate_code,
    validate_name,
};
use super::repo;

pub(super) struct PositionCategoryPage {
    pub items: Vec<PositionCategoryDto>,
    pub total: i64,
}

pub(super) async fn list(
    pool: &PgPool,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<PositionCategoryPage, AppError> {
    let (items, total) = repo::list_paged(pool, search, page).await?;
    Ok(PositionCategoryPage { items, total })
}

pub(super) async fn get(pool: &PgPool, id: Uuid) -> Result<PositionCategoryDto, AppError> {
    repo::find_by_id(pool, id).await
}

pub(super) async fn create(
    pool: &PgPool,
    input: CreatePositionCategoryInput,
) -> Result<PositionCategoryDto, AppError> {
    let code = validate_code(&input.code)?;
    let name = validate_name(&input.name)?;
    repo::insert(pool, &code, &name).await
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdatePositionCategoryInput,
) -> Result<PositionCategoryDto, AppError> {
    let name = input.name.as_deref().map(validate_name).transpose()?;
    repo::update_name(pool, id, name.as_deref()).await
}

pub(super) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    repo::soft_delete(pool, id).await
}
