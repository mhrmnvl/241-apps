use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    AlbumVersionInput, GalleryAlbumDto, PublishAlbumInput, to_album_dto, validate_schedule_time,
    validate_version,
};
use super::super::repo::{album_lifecycle, photos as photo_repo};
use super::albums::{lock_and_check_version_tx, version_conflict};
use super::sync_album_media_tx;
use crate::shared::error::PortalHttpError;
use crate::state::PortalState;

pub(crate) async fn publish_album(
    state: &PortalState,
    id: Uuid,
    input: PublishAlbumInput,
) -> Result<GalleryAlbumDto, PortalHttpError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let existing = lock_and_check_version_tx(&mut tx, id, version).await?;
    let photo_file_ids = photo_repo::find_album_photo_file_ids_tx(&mut tx, id).await?;
    if photo_file_ids.is_empty() {
        return Err(PortalHttpError::unprocessable(
            "INCOMPLETE_CONTENT",
            "Album belum memiliki foto untuk dipublikasikan",
            vec!["photos".to_owned()],
        ));
    }
    let schedule = validate_schedule_time(input.scheduled_at, now)?;
    let updated = album_lifecycle::publish_album_tx(
        &mut tx,
        id,
        version,
        schedule.status,
        schedule.published_at,
        schedule.scheduled_at,
        now,
    )
    .await?
    .ok_or_else(version_conflict)?;
    sync_album_media_tx(&mut tx, id, existing.cover_file_id, photo_file_ids).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_album_dto(updated))
}

pub(crate) async fn unpublish_album(
    state: &PortalState,
    id: Uuid,
    input: AlbumVersionInput,
) -> Result<GalleryAlbumDto, AppError> {
    let version = validate_version(input.version)?;
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version_tx(&mut tx, id, version).await?;
    let updated = album_lifecycle::unpublish_album_tx(&mut tx, id, version, Timestamp::now())
        .await?
        .ok_or_else(version_conflict)?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_album_dto(updated))
}

pub(crate) async fn delete_album(state: &PortalState, id: Uuid) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    if !album_lifecycle::soft_delete_album_tx(&mut tx, id, Timestamp::now()).await? {
        return Err(AppError::not_found("Album tidak ditemukan"));
    }
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(())
}

pub(crate) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: Timestamp,
) -> Result<u64, AppError> {
    album_lifecycle::normalize_due_scheduled(pool, now).await
}
