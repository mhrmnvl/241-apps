use std::collections::HashSet;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    CreateTagInput, PostTagDto, PostTagRefDto, UpdateTagInput, dedup_tags_for_resolve,
    escape_like_pattern, validate_tag_name_and_slug, validate_tag_rename,
};
use super::super::repo::tags as repo;
use super::cached_public;
use crate::state::PortalState;

const PUBLIC_TAGS_CACHE_KEY: &str = "public:tags";

pub(crate) async fn list_tags(
    state: &PortalState,
    search: Option<&str>,
) -> Result<Vec<PostTagDto>, AppError> {
    let pattern = escape_like_pattern(search);
    repo::list_tags(&state.pool, pattern.as_deref()).await
}

pub(crate) async fn create_tag(
    state: &PortalState,
    input: CreateTagInput,
) -> Result<PostTagDto, AppError> {
    let validated = validate_tag_name_and_slug(&input.name)?;
    let created = repo::insert_tag(&state.pool, &validated).await?;
    state.public_cache.invalidate().await;
    Ok(created)
}

pub(crate) async fn update_tag(
    state: &PortalState,
    id: Uuid,
    input: UpdateTagInput,
) -> Result<PostTagDto, AppError> {
    let name = validate_tag_rename(&input.name)?;
    let updated = repo::rename_tag(&state.pool, id, &name)
        .await?
        .ok_or_else(|| AppError::not_found("Tag tidak ditemukan"))?;
    state.public_cache.invalidate().await;
    Ok(updated)
}

pub(crate) async fn delete_tag(state: &PortalState, id: Uuid) -> Result<(), AppError> {
    if !repo::delete_tag(&state.pool, id).await? {
        return Err(AppError::not_found("Tag tidak ditemukan"));
    }
    state.public_cache.invalidate().await;
    Ok(())
}

pub(crate) async fn list_public_tags(state: &PortalState) -> Result<Vec<PostTagDto>, AppError> {
    cached_public(&state.public_cache, PUBLIC_TAGS_CACHE_KEY, || async {
        repo::list_tags(&state.pool, None).await
    })
    .await
}

#[allow(dead_code, reason = "consumed by posts module")]
pub(crate) async fn resolve_or_create_tags_tx(
    tx: &mut Transaction<'_, Postgres>,
    names: &[String],
) -> Result<Vec<PostTagRefDto>, AppError> {
    let tags = dedup_tags_for_resolve(names)?;
    repo::resolve_or_create_tags_tx(tx, &tags).await
}

#[allow(dead_code, reason = "consumed by posts module")]
pub(crate) async fn set_post_tags_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_id: Uuid,
    tag_ids: &[Uuid],
) -> Result<(), AppError> {
    let mut seen = HashSet::with_capacity(tag_ids.len());
    let unique_ids: Vec<Uuid> = tag_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect();
    repo::set_post_tags_tx(tx, post_id, &unique_ids).await
}
