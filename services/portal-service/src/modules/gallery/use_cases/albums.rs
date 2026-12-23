use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use platform_core::patch::PatchField;
use platform_core::response::PaginatedResponse;
use platform_core::sql::contains_pattern;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    AdminAlbumListQuery, AlbumRecord, CreateAlbumInput, GalleryAlbumDetailDto, GalleryAlbumDto,
    GalleryAlbumListItemDto, UpdateAlbumInput, ValidatedAlbumUpdate, apply_patch, to_album_dto,
    to_photo_admin_dto,
};
use super::super::repo::albums::UpdateAlbumParams;
use super::super::repo::{album_slugs, albums as album_repo, photos as photo_repo};
use super::{invalidate_if_visible, sync_album_media_from_db_tx, sync_album_media_tx};
use crate::modules::files;
use crate::shared::slug::to_unique_slug;
use crate::state::PortalState;

pub(super) fn version_conflict() -> AppError {
    AppError::conflict("CONCURRENT_MODIFICATION")
}

pub(super) async fn lock_and_check_version_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
) -> Result<AlbumRecord, AppError> {
    let existing = album_repo::lock_active_album_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("ALBUM_NOT_FOUND"))?;
    if existing.version != expected_version {
        return Err(version_conflict());
    }
    Ok(existing)
}

pub(crate) async fn list_admin_albums(
    state: &PortalState,
    query: AdminAlbumListQuery,
) -> Result<PaginatedResponse<GalleryAlbumListItemDto>, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: query.page,
        limit: query.limit.or(Some(10)),
    }
    .validated()?;
    let search_pattern = contains_pattern(query.search.as_deref());
    let include_deleted = query.include_deleted.unwrap_or(false);
    let (items, total) = album_repo::find_admin_albums(
        &state.pool,
        search_pattern.as_deref(),
        include_deleted,
        limit,
        offset,
    )
    .await?;
    Ok(PaginatedResponse::new(items, total, page, limit))
}

pub(crate) async fn get_admin_album(
    state: &PortalState,
    id: Uuid,
) -> Result<GalleryAlbumDetailDto, AppError> {
    let album = album_repo::find_active_album_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("ALBUM_NOT_FOUND"))?;
    let photos = photo_repo::find_album_photos(&state.pool, id, 200).await?;
    let dto = to_album_dto(album);
    Ok(GalleryAlbumDetailDto {
        id: dto.id,
        title: dto.title,
        slug: dto.slug,
        description: dto.description,
        event_date: dto.event_date,
        cover_file_id: dto.cover_file_id,
        cover_image_url: dto.cover_image_url,
        status: dto.status,
        published_at: dto.published_at,
        scheduled_at: dto.scheduled_at,
        author_id: dto.author_id,
        version: dto.version,
        created_at: dto.created_at,
        updated_at: dto.updated_at,
        photos: photos.into_iter().map(to_photo_admin_dto).collect(),
    })
}

pub(crate) async fn create_album(
    state: &PortalState,
    actor_id: Uuid,
    input: CreateAlbumInput,
) -> Result<GalleryAlbumDto, AppError> {
    let cmd = input.validate()?;
    let mut tx = state.pool.begin().await?;
    album_slugs::acquire_album_slug_lock_tx(&mut tx, &cmd.base_slug).await?;
    let taken = album_slugs::find_taken_album_slugs_tx(&mut tx, &cmd.base_slug).await?;
    let slug = to_unique_slug(&cmd.base_slug, &taken)?;
    if let Some(cover_id) = cmd.cover_file_id {
        files::assert_active_file_tx(&mut tx, cover_id).await?;
    }
    let created = album_repo::insert_album_tx(
        &mut tx,
        &cmd.title,
        &slug,
        cmd.description.as_deref(),
        cmd.event_date,
        cmd.cover_file_id,
        actor_id,
    )
    .await?;
    sync_album_media_tx(&mut tx, created.id, created.cover_file_id, Vec::new()).await?;
    tx.commit().await?;
    Ok(to_album_dto(created))
}

async fn resolve_album_slug_tx(
    tx: &mut Transaction<'_, Postgres>,
    existing: &AlbumRecord,
    requested_slug: Option<&str>,
) -> Result<String, AppError> {
    let Some(next_slug) = requested_slug else {
        return Ok(existing.slug.clone());
    };
    if next_slug == existing.slug {
        return Ok(existing.slug.clone());
    }
    album_slugs::acquire_album_slug_lock_tx(tx, next_slug).await?;
    album_slugs::assert_explicit_slug_available_tx(tx, next_slug, existing.id).await?;
    Ok(next_slug.to_owned())
}

async fn persist_album_update(
    state: &PortalState,
    id: Uuid,
    cmd: ValidatedAlbumUpdate,
) -> Result<AlbumRecord, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = lock_and_check_version_tx(&mut tx, id, cmd.version).await?;
    let slug = resolve_album_slug_tx(&mut tx, &existing, cmd.slug.as_deref()).await?;
    if let PatchField::Set(cover_id) = cmd.cover_file_id {
        files::assert_active_file_tx(&mut tx, cover_id).await?;
    }
    let title = cmd.title.unwrap_or(existing.title);
    let description = apply_patch(existing.description, cmd.description);
    let event_date = cmd.event_date.unwrap_or(existing.event_date);
    let cover_file_id = apply_patch(existing.cover_file_id, cmd.cover_file_id);
    let updated = album_repo::update_album_fields_tx(
        &mut tx,
        UpdateAlbumParams {
            id,
            expected_version: cmd.version,
            title: &title,
            slug: &slug,
            description: description.as_deref(),
            event_date,
            cover_file_id,
            now: Timestamp::now(),
        },
    )
    .await?
    .ok_or_else(version_conflict)?;
    sync_album_media_from_db_tx(&mut tx, updated.id, updated.cover_file_id).await?;
    tx.commit().await?;
    Ok(updated)
}

pub(crate) async fn update_album(
    state: &PortalState,
    id: Uuid,
    input: UpdateAlbumInput,
) -> Result<GalleryAlbumDto, AppError> {
    let cmd = input.validate()?;
    let updated = persist_album_update(state, id, cmd).await?;
    invalidate_if_visible(state, updated.status).await;
    Ok(to_album_dto(updated))
}
