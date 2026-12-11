pub(crate) mod navigation;
pub(crate) mod pages;
pub(crate) mod public_reads;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::media::{self, MediaOwnerColumn, SyncMediaUsageCommand};
use crate::shared::visibility::ContentStatus;
use crate::state::PortalState;

pub(crate) async fn sync_page_media_tx(
    tx: &mut Transaction<'_, Postgres>,
    page_id: Uuid,
    body: String,
) -> Result<(), AppError> {
    media::replace_usages_tx(
        tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::PageId,
            owner_id: page_id,
            body: Some(body),
            cover_file_id: None,
            attachment_file_id: None,
            album_photo_file_ids: Vec::new(),
            profile_file_ids: Vec::new(),
        },
    )
    .await
}

pub(crate) async fn invalidate_if_visible(state: &PortalState, status: ContentStatus) {
    if matches!(status, ContentStatus::Published | ContentStatus::Scheduled) {
        state.public_cache.invalidate().await;
    }
}
