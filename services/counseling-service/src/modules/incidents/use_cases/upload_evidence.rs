use platform_core::error::AppError;
use platform_core::storage::UploadPolicy;
use serde_json::json;
use uuid::Uuid;

use crate::modules::attachments::{OwnerModule, delete_if_unreferenced, store_attachment};
use crate::modules::incidents::domain::{check_len, trim_opt};
use crate::modules::incidents::repo;
use crate::modules::incidents::use_cases::{IncidentEvidenceDto, write_incident_audit};
use crate::state::CounselingState;

pub(crate) struct UploadEvidenceCommand {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub caption: Option<String>,
    pub sort_order: i32,
}

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    incident_id: Uuid,
    cmd: UploadEvidenceCommand,
) -> Result<IncidentEvidenceDto, AppError> {
    let caption = trim_opt(cmd.caption);
    if let Some(ref value) = caption {
        check_len(value, "Keterangan bukti", 255)?;
    }
    repo::queries::ensure_active_incident_exists(&state.pool, incident_id).await?;
    let attachment = store_attachment(
        state,
        OwnerModule::Incident,
        "incidents",
        actor_uuid,
        &cmd.file_name,
        cmd.bytes,
        UploadPolicy::evidence(),
    )
    .await?;
    let attachment_id = attachment.id;
    let record = match repo::evidences::insert_evidence_with_lock(
        &state.pool,
        incident_id,
        attachment,
        caption.as_deref(),
        cmd.sort_order,
    )
    .await
    {
        Ok(record) => record,
        Err(err) => {
            let _ = delete_if_unreferenced(state, attachment_id).await;
            return Err(err);
        }
    };
    let dto = IncidentEvidenceDto::from(record);
    write_incident_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.incident_evidence.uploaded",
        "incident_evidence",
        dto.id,
        Some(json!({
            "incidentId": incident_id,
            "attachmentId": dto.attachment.id,
            "originalName": dto.attachment.original_name,
        })),
    )
    .await;
    Ok(dto)
}
