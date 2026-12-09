use serde_json::json;
use uuid::Uuid;

use platform_core::error::AppError;

use crate::modules::attachments::delete_if_unreferenced;
use crate::modules::letters::repo;
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let attachment_ids =
        repo::lifecycle_cmds::soft_delete_draft_letter(&state.pool, id, actor_uuid).await?;
    for att_id in attachment_ids {
        let _ = delete_if_unreferenced(state, att_id).await;
    }
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter.deleted",
        "counseling_letter",
        id,
        Some(json!({ "deleted": true })),
    )
    .await;
    Ok(())
}
