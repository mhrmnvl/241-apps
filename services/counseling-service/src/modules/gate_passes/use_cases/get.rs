use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::gate_passes::repo;
use crate::modules::gate_passes::use_cases::{GatePassDto, map_gate_pass_dto, resolve_user_names};
use crate::state::CounselingState;

pub(crate) async fn execute(state: &CounselingState, id: Uuid) -> Result<GatePassDto, AppError> {
    let record = repo::queries::find_by_id(&state.pool, id).await?;
    let names = resolve_user_names(state, &[record.approved_by_user_id]).await?;
    Ok(map_gate_pass_dto(record, &names))
}
