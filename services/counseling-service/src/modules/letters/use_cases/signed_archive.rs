use platform_core::error::AppError;
use platform_core::storage::UploadPolicy;
use serde_json::json;
use uuid::Uuid;

use crate::modules::attachments::{OwnerModule, delete_if_unreferenced, store_attachment};
use crate::modules::letters::repo;
use crate::modules::letters::use_cases::detail_mapper::load_and_map_letter_detail;
use crate::modules::letters::use_cases::dto::LetterDetailDto;
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
    file_name: &str,
    bytes: Vec<u8>,
) -> Result<LetterDetailDto, AppError> {
    let status = repo::queries::find_letter_status(&state.pool, id).await?;
    if !status.can_archive_or_void() {
        return Err(AppError::conflict(
            "LETTER_CANNOT_ARCHIVE",
            "Scan bertanda tangan hanya dapat diunggah untuk surat berstatus ISSUED atau SIGNED_ARCHIVED",
        ));
    }
    let attachment = store_attachment(
        state,
        OwnerModule::LetterArchive,
        "letter-archives",
        actor_uuid,
        file_name,
        bytes,
        UploadPolicy::evidence(),
    )
    .await?;
    let new_id = attachment.id;
    let (updated, old_archive_id) =
        match repo::lifecycle_cmds::set_signed_archive(&state.pool, id, actor_uuid, new_id).await {
            Ok(res) => res,
            Err(err) => {
                let _ = delete_if_unreferenced(state, new_id).await;
                return Err(err);
            }
        };
    if let Some(prev_id) = old_archive_id
        && prev_id != new_id
    {
        let _ = delete_if_unreferenced(state, prev_id).await;
    }
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter.signed_archived",
        "counseling_letter",
        updated.id,
        Some(json!({
            "letterNumber": updated.letter_number,
            "signedArchiveAttachmentId": new_id,
        })),
    )
    .await;
    load_and_map_letter_detail(state, updated, true).await
}
