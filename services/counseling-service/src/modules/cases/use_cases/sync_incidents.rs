use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::cases::domain::SyncCaseIncidentsInput;
use crate::modules::cases::repo;
use crate::modules::cases::use_cases::dto::{CaseDetailDto, map_case_detail};
use crate::modules::cases::use_cases::{resolve_user_names_best_effort, write_case_audit};
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    case_id: Uuid,
    input: SyncCaseIncidentsInput,
) -> Result<CaseDetailDto, AppError> {
    let updated =
        repo::incidents::sync_incidents(&state.pool, case_id, &input.incident_ids).await?;
    write_case_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.case.incidents_synced",
        "counseling_case",
        updated.id,
        Some(json!({
            "caseNumber": updated.case_number,
            "incidentCount": updated.incident_count,
        })),
    )
    .await;
    let ids: Vec<Uuid> = updated.assigned_counselor_user_id.into_iter().collect();
    let names = resolve_user_names_best_effort(state, &ids).await;
    let linked = repo::queries::list_linked_incidents(&state.pool, case_id).await?;
    Ok(map_case_detail(updated, linked, &names))
}
