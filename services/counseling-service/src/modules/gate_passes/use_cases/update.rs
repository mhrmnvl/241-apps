use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::gate_passes::domain::UpdateGatePassInput;
use crate::modules::gate_passes::repo;
use crate::modules::gate_passes::use_cases::{
    GatePassDto, map_gate_pass_dto, resolve_user_names_best_effort, write_gate_pass_audit,
};
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    id: Uuid,
    input: UpdateGatePassInput,
) -> Result<GatePassDto, AppError> {
    let validated = input.validate()?;
    let updated = repo::commands::update_gate_pass(&state.pool, id, &validated).await?;
    write_gate_pass_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling-gate-passes.update",
        updated.id,
        serde_json::to_value(updated.status).ok(),
    )
    .await;
    let names = resolve_user_names_best_effort(state, &[updated.approved_by_user_id]).await;
    Ok(map_gate_pass_dto(updated, &names))
}
