pub(crate) mod admin;
pub(crate) mod lifecycle;
pub(crate) mod public_reads;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::media::{self, MediaOwnerColumn, SyncMediaUsageCommand};
use crate::shared::visibility::ContentStatus;
use crate::state::PortalState;

pub(crate) async fn sync_agenda_media_tx(
    tx: &mut Transaction<'_, Postgres>,
    agenda_id: Uuid,
    description: String,
    cover_file_id: Option<Uuid>,
) -> Result<(), AppError> {
    media::replace_usages_tx(
        tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::AgendaId,
            owner_id: agenda_id,
            body: Some(description),
            cover_file_id,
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
