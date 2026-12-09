use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::attachments::delete_if_unreferenced;
use crate::modules::incidents::repo;
use crate::modules::incidents::use_cases::write_incident_audit;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    incident_id: Uuid,
    evidence_id: Uuid,
) -> Result<(), AppError> {
    let attachment_id = repo::evidences::delete_evidence_returning_attachment(
        &state.pool,
        incident_id,
        evidence_id,
    )
    .await?;
    let storage_deleted = delete_if_unreferenced(state, attachment_id).await?;
    write_incident_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.incident_evidence.deleted",
        "incident_evidence",
        evidence_id,
        Some(json!({
            "incidentId": incident_id,
            "attachmentId": attachment_id,
            "storageDeleted": storage_deleted,
        })),
    )
    .await;
    Ok(())
}
