use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    AddAlbumPhotoInput, GalleryPhotoAdminDto, ReorderAlbumPhotosInput, UpdateAlbumPhotoInput,
    to_photo_admin_dto, validate_reorder_ids,
};
use super::super::repo::{albums as album_repo, photos as photo_repo};
use super::{invalidate_if_visible, sync_album_media_from_db_tx};
use crate::modules::files;
use crate::state::PortalState;

pub(crate) async fn add_photo(
    state: &PortalState,
    album_id: Uuid,
    input: AddAlbumPhotoInput,
) -> Result<GalleryPhotoAdminDto, AppError> {
    let cmd = input.validate()?;
    files::assert_active_file(&state.pool, cmd.file_id).await?;
    let mut tx = state.pool.begin().await?;
    let album = album_repo::lock_active_album_tx(&mut tx, album_id)
        .await?
        .ok_or_else(|| AppError::not_found("Album tidak ditemukan"))?;
    let next_order = photo_repo::next_photo_display_order_tx(&mut tx, album_id).await?;
    let inserted = photo_repo::insert_album_photo_tx(
        &mut tx,
        album_id,
        cmd.file_id,
        cmd.caption.as_deref(),
        &cmd.alt_text,
        next_order,
    )
    .await?;
    sync_album_media_from_db_tx(&mut tx, album_id, album.cover_file_id).await?;
    tx.commit().await?;
    invalidate_if_visible(state, album.status).await;
    Ok(to_photo_admin_dto(inserted))
}

pub(crate) async fn reorder_photos(
    state: &PortalState,
    album_id: Uuid,
    input: ReorderAlbumPhotosInput,
) -> Result<(), AppError> {
    let orders: Vec<i32> = (0..input.photo_ids.len())
        .map(i32::try_from)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| AppError::bad_request("Jumlah foto melebihi batas urutan"))?;
    let mut tx = state.pool.begin().await?;
    let album = album_repo::lock_active_album_tx(&mut tx, album_id)
        .await?
        .ok_or_else(|| AppError::not_found("Album tidak ditemukan"))?;
    let existing_ids = photo_repo::find_album_photo_ids_tx(&mut tx, album_id).await?;
    validate_reorder_ids(&input.photo_ids, &existing_ids)?;
    photo_repo::reorder_album_photos_tx(&mut tx, album_id, &input.photo_ids, &orders).await?;
    tx.commit().await?;
    invalidate_if_visible(state, album.status).await;
    Ok(())
}

pub(crate) async fn update_photo(
    state: &PortalState,
    album_id: Uuid,
    photo_id: Uuid,
    input: UpdateAlbumPhotoInput,
) -> Result<GalleryPhotoAdminDto, AppError> {
    let cmd = input.validate()?;
    let mut tx = state.pool.begin().await?;
    let album = album_repo::lock_active_album_tx(&mut tx, album_id)
        .await?
        .ok_or_else(|| AppError::not_found("Album tidak ditemukan"))?;
    let updated = photo_repo::update_album_photo_tx(
        &mut tx,
        album_id,
        photo_id,
        &cmd.caption,
        cmd.alt_text.as_deref(),
    )
    .await?
    .ok_or_else(|| AppError::not_found("Foto tidak ditemukan"))?;
    tx.commit().await?;
    invalidate_if_visible(state, album.status).await;
    Ok(to_photo_admin_dto(updated))
}

pub(crate) async fn delete_photo(
    state: &PortalState,
    album_id: Uuid,
    photo_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    let album = album_repo::lock_active_album_tx(&mut tx, album_id)
        .await?
        .ok_or_else(|| AppError::not_found("Album tidak ditemukan"))?;
    if !photo_repo::delete_album_photo_tx(&mut tx, album_id, photo_id).await? {
        return Err(AppError::not_found("Foto tidak ditemukan"));
    }
    sync_album_media_from_db_tx(&mut tx, album_id, album.cover_file_id).await?;
    tx.commit().await?;
    invalidate_if_visible(state, album.status).await;
    Ok(())
}
