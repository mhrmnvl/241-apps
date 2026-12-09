use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::incidents::repo;
use crate::modules::incidents::use_cases::write_incident_audit;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    id: Uuid,
) -> Result<(), AppError> {
    repo::commands::soft_delete(&state.pool, id).await?;
    write_incident_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.incident.deleted",
        "student_incident",
        id,
        None,
    )
    .await;
    Ok(())
}
