use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    CreateCategoryInput, PostCategoryDto, PublicPostCategoryDto, UpdateCategoryInput,
};
use super::super::repo::categories as repo;
use crate::shared::error::PortalHttpError;
use crate::state::PortalState;

const PUBLIC_CATEGORIES_CACHE_KEY: &str = "public:categories";

pub(crate) async fn list_categories(state: &PortalState) -> Result<Vec<PostCategoryDto>, AppError> {
    repo::list_categories(&state.pool).await
}

pub(crate) async fn create_category(
    state: &PortalState,
    input: CreateCategoryInput,
) -> Result<PostCategoryDto, AppError> {
    let validated = input.validate()?;
    let created = repo::insert_category(&state.pool, &validated).await?;
    state.public_cache.invalidate().await;
    Ok(created)
}

pub(crate) async fn update_category(
    state: &PortalState,
    id: Uuid,
    input: UpdateCategoryInput,
) -> Result<PostCategoryDto, AppError> {
    let validated = input.validate()?;
    let updated = repo::update_category(&state.pool, id, &validated)
        .await?
        .ok_or_else(|| AppError::not_found("Kategori tidak ditemukan"))?;
    state.public_cache.invalidate().await;
    Ok(updated)
}

pub(crate) async fn delete_category(state: &PortalState, id: Uuid) -> Result<(), PortalHttpError> {
    let mut tx = state.pool.begin().await?;
    if !repo::lock_active_category_tx(&mut tx, id).await? {
        return Err(AppError::not_found("Kategori tidak ditemukan").into());
    }
    let (count, sample_titles) = repo::count_and_sample_category_posts_tx(&mut tx, id).await?;
    if count > 0 {
        return Err(PortalHttpError::category_in_use(
            "Kategori masih digunakan oleh konten dan tidak dapat dihapus",
            count,
            sample_titles,
        ));
    }
    repo::soft_delete_category_tx(&mut tx, id, Timestamp::now()).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(())
}

pub(crate) async fn list_public_categories(
    state: &PortalState,
) -> Result<Vec<PublicPostCategoryDto>, AppError> {
    state
        .public_cache
        .get_or_load(PUBLIC_CATEGORIES_CACHE_KEY.to_owned(), || async {
            repo::list_public_categories(&state.pool, Timestamp::now()).await
        })
        .await
}
