use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::cases::repo;
use crate::modules::cases::use_cases::write_case_audit;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    repo::commands::soft_delete_case(&state.pool, id, actor_uuid).await?;
    write_case_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.case.deleted",
        "counseling_case",
        id,
        None,
    )
    .await;
    Ok(())
}
