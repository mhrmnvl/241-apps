use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::incidents::domain::UpdateIncidentInput;
use crate::modules::incidents::repo;
use crate::modules::incidents::use_cases::{
    IncidentDetailDto, map_incident_detail, resolve_user_names, write_incident_audit,
};
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    id: Uuid,
    input: UpdateIncidentInput,
) -> Result<IncidentDetailDto, AppError> {
    let kind = repo::queries::ensure_active_incident_exists(&state.pool, id).await?;
    let validated = input.validate(kind)?;
    if let PatchField::Set(rule_id) = validated.ethics_rule_id {
        repo::queries::find_active_ethics_rule(&state.pool, rule_id).await?;
    }
    let updated = repo::commands::update(&state.pool, id, &validated).await?;
    let evidences = repo::evidences::list_for_incident(&state.pool, id).await?;
    let names = resolve_user_names(
        state,
        &[updated.reported_by_user_id, updated.recorded_by_user_id],
    )
    .await?;
    let detail = map_incident_detail(updated, evidences, &names);
    write_incident_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.incident.updated",
        "student_incident",
        detail.id,
        serde_json::to_value(&detail).ok(),
    )
    .await;
    Ok(detail)
}
