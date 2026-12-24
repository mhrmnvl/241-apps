use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::gate_passes::repo;
use crate::modules::gate_passes::use_cases::write_gate_pass_audit;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    id: Uuid,
) -> Result<(), AppError> {
    repo::commands::soft_delete_gate_pass(&state.pool, id).await?;
    write_gate_pass_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling-gate-passes.delete",
        id,
        None,
    )
    .await;
    Ok(())
}
