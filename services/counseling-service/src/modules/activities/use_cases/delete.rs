use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::activities::repo;
use crate::modules::activities::use_cases::write_activity_audit;
use crate::modules::attachments::delete_if_unreferenced;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let attachment_ids = repo::commands::soft_delete_activity(&state.pool, id, actor_uuid).await?;
    for att_id in attachment_ids {
        let _ = delete_if_unreferenced(state, att_id).await;
    }
    write_activity_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.activity.deleted",
        "student_activity",
        id,
        None,
    )
    .await;
    Ok(())
}
