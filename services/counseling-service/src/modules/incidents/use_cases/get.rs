use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::incidents::repo;
use crate::modules::incidents::use_cases::{
    IncidentDetailDto, map_incident_detail, resolve_user_names,
};
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    id: Uuid,
) -> Result<IncidentDetailDto, AppError> {
    let record = repo::queries::find_by_id(&state.pool, id).await?;
    let evidences = repo::evidences::list_for_incident(&state.pool, id).await?;
    let names = resolve_user_names(
        state,
        &[record.reported_by_user_id, record.recorded_by_user_id],
    )
    .await?;
    Ok(map_incident_detail(record, evidences, &names))
}
