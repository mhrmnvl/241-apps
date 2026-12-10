pub(crate) mod album_lifecycle;
pub(crate) mod albums;
pub(crate) mod photos;
pub(crate) mod public_reads;

use std::future::Future;

use platform_core::error::AppError;
use serde::Serialize;
use serde::de::DeserializeOwned;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::repo::photos as photo_repo;
use crate::modules::media::{self, MediaOwnerColumn, SyncMediaUsageCommand};
use crate::shared::public_cache::PublicCache;
use crate::shared::visibility::ContentStatus;
use crate::state::PortalState;

pub(crate) async fn sync_album_media_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
    cover_file_id: Option<Uuid>,
    photo_file_ids: Vec<Uuid>,
) -> Result<(), AppError> {
    media::replace_usages_tx(
        tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::AlbumId,
            owner_id: album_id,
            body: None,
            cover_file_id,
            attachment_file_id: None,
            album_photo_file_ids: photo_file_ids,
            profile_file_ids: Vec::new(),
        },
    )
    .await
}

pub(crate) async fn sync_album_media_from_db_tx(
    tx: &mut Transaction<'_, Postgres>,
    album_id: Uuid,
    cover_file_id: Option<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let photo_file_ids = photo_repo::find_album_photo_file_ids_tx(tx, album_id).await?;
    sync_album_media_tx(tx, album_id, cover_file_id, photo_file_ids.clone()).await?;
    Ok(photo_file_ids)
}

pub(crate) async fn invalidate_if_visible(state: &PortalState, status: ContentStatus) {
    if matches!(status, ContentStatus::Published | ContentStatus::Scheduled) {
        state.public_cache.invalidate().await;
    }
}

pub(crate) async fn cached_public<T, F, Fut>(
    cache: &PublicCache,
    key: &str,
    loader: F,
) -> Result<T, AppError>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, AppError>>,
{
    if let Some(cached) = cache.get_json(key).await
        && let Ok(parsed) = serde_json::from_value::<T>(cached)
    {
        return Ok(parsed);
    }
    let data = loader().await?;
    if let Ok(json) = serde_json::to_value(&data) {
        cache.insert_json(key.to_owned(), json).await;
    }
    Ok(data)
}
