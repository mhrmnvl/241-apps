use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    AdminPageListQuery, CreatePageInput, PageRecord, PageVersionInput, PortalPageDto,
    UpdatePageInput, ValidatedPageUpdate, merge_page_update, to_portal_page_dto,
    validate_publish_ready, validate_version,
};
use super::super::repo::pages::{InsertPageParams, UpdatePageParams};
use super::super::repo::{pages as pages_repo, slugs};
use super::{invalidate_if_visible, sync_page_media_tx};
use crate::shared::slug::to_unique_slug;
use crate::state::PortalState;

fn version_conflict() -> AppError {
    AppError::conflict(
        "CONFLICT_VERSION",
        "Versi halaman sudah berubah, silakan muat ulang",
    )
}

async fn lock_and_check_version_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
) -> Result<PageRecord, AppError> {
    let existing = pages_repo::lock_active_page_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Halaman tidak ditemukan"))?;
    if existing.version != expected_version {
        return Err(version_conflict());
    }
    Ok(existing)
}

pub(crate) async fn list_pages(
    state: &PortalState,
    query: AdminPageListQuery,
) -> Result<Vec<PortalPageDto>, AppError> {
    let rows = pages_repo::list_pages(&state.pool, query.include_deleted.unwrap_or(false)).await?;
    Ok(rows.into_iter().map(to_portal_page_dto).collect())
}

pub(crate) async fn get_page(state: &PortalState, id: Uuid) -> Result<PortalPageDto, AppError> {
    let row = pages_repo::find_active_page_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Halaman tidak ditemukan"))?;
    Ok(to_portal_page_dto(row))
}

pub(crate) async fn create_page(
    state: &PortalState,
    actor_id: Uuid,
    input: CreatePageInput,
) -> Result<PortalPageDto, AppError> {
    let cmd = input.validate()?;
    let mut tx = state.pool.begin().await?;
    slugs::acquire_page_slug_lock_tx(&mut tx, &cmd.base_slug).await?;
    let taken = slugs::find_taken_page_slugs_tx(&mut tx, &cmd.base_slug).await?;
    let slug = to_unique_slug(&cmd.base_slug, &taken)?;
    let created = pages_repo::insert_page_tx(
        &mut tx,
        InsertPageParams {
            title: &cmd.title,
            slug: &slug,
            body: &cmd.body,
            meta_title: cmd.meta_title.as_deref(),
            meta_description: cmd.meta_description.as_deref(),
            author_id: actor_id,
        },
    )
    .await?;
    sync_page_media_tx(&mut tx, created.id, cmd.body).await?;
    tx.commit().await?;
    Ok(to_portal_page_dto(created))
}

async fn handle_slug_change_tx(
    tx: &mut Transaction<'_, Postgres>,
    existing: &PageRecord,
    requested_slug: Option<&str>,
) -> Result<String, AppError> {
    let Some(next_slug) = requested_slug else {
        return Ok(existing.slug.clone());
    };
    if next_slug == existing.slug {
        return Ok(existing.slug.clone());
    }
    slugs::acquire_page_slug_lock_tx(tx, next_slug).await?;
    slugs::assert_explicit_slug_available_tx(tx, next_slug, existing.id).await?;
    slugs::delete_slug_history_entry_tx(tx, next_slug).await?;
    if existing.published_at.is_some() {
        slugs::upsert_slug_history_tx(tx, existing.id, &existing.slug).await?;
    }
    Ok(next_slug.to_owned())
}

async fn persist_page_update(
    state: &PortalState,
    id: Uuid,
    cmd: ValidatedPageUpdate,
) -> Result<PageRecord, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = lock_and_check_version_tx(&mut tx, id, cmd.version).await?;
    let next_slug = handle_slug_change_tx(&mut tx, &existing, cmd.slug.as_deref()).await?;
    let merged = merge_page_update(existing, next_slug, cmd);
    let updated = pages_repo::update_page_fields_tx(
        &mut tx,
        UpdatePageParams {
            id,
            expected_version: merged.expected_version,
            title: &merged.title,
            slug: &merged.slug,
            body: &merged.body,
            meta_title: merged.meta_title.as_deref(),
            meta_description: merged.meta_description.as_deref(),
            now: Timestamp::now(),
        },
    )
    .await?
    .ok_or_else(version_conflict)?;
    sync_page_media_tx(&mut tx, updated.id, merged.body).await?;
    tx.commit().await?;
    Ok(updated)
}

pub(crate) async fn update_page(
    state: &PortalState,
    id: Uuid,
    input: UpdatePageInput,
) -> Result<PortalPageDto, AppError> {
    let cmd = input.validate()?;
    let updated = persist_page_update(state, id, cmd).await?;
    invalidate_if_visible(state, updated.status).await;
    Ok(to_portal_page_dto(updated))
}

pub(crate) async fn publish_page(
    state: &PortalState,
    id: Uuid,
    input: PageVersionInput,
) -> Result<PortalPageDto, AppError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let existing = lock_and_check_version_tx(&mut tx, id, version).await?;
    validate_publish_ready(&existing)?;
    let published_at = existing.published_at.unwrap_or(now);
    let updated = pages_repo::publish_page_tx(&mut tx, id, version, published_at, now)
        .await?
        .ok_or_else(version_conflict)?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_portal_page_dto(updated))
}

pub(crate) async fn unpublish_page(
    state: &PortalState,
    id: Uuid,
    input: PageVersionInput,
) -> Result<PortalPageDto, AppError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version_tx(&mut tx, id, version).await?;
    let updated = pages_repo::unpublish_page_tx(&mut tx, id, version, now)
        .await?
        .ok_or_else(version_conflict)?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_portal_page_dto(updated))
}

pub(crate) async fn delete_page(state: &PortalState, id: Uuid) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    if !pages_repo::soft_delete_page_tx(&mut tx, id, Timestamp::now()).await? {
        return Err(AppError::not_found("Halaman tidak ditemukan"));
    }
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(())
}
