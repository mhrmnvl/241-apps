use platform_core::error::AppError;
use platform_core::storage::UploadPolicy;
use serde_json::json;
use uuid::Uuid;

use crate::modules::attachments::{OwnerModule, delete_if_unreferenced, store_attachment};
use crate::modules::letters::domain::{
    LinkEvidenceInput, UpdateLetterAttachmentInput, check_len, truncate_chars,
};
use crate::modules::letters::repo;
use crate::modules::letters::use_cases::dto::LetterAttachmentDto;
use crate::modules::letters::use_cases::write_letter_audit;
use crate::state::CounselingState;

pub(crate) struct UploadLetterAttachmentCommand {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub label: Option<String>,
    pub include_in_print: bool,
    pub sort_order: i32,
}

pub(crate) async fn link_evidence(
    state: &CounselingState,
    actor_user_id: &str,
    letter_id: Uuid,
    input: LinkEvidenceInput,
) -> Result<LetterAttachmentDto, AppError> {
    let validated = input.validate()?;
    let record =
        repo::attachments::link_incident_evidence(&state.pool, letter_id, &validated).await?;
    let dto = LetterAttachmentDto::from(record);
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter_attachment.linked",
        "counseling_letter_attachment",
        dto.id,
        Some(json!({
            "letterId": letter_id,
            "attachmentId": dto.attachment.id,
            "sourceIncidentEvidenceId": dto.source_incident_evidence_id,
        })),
    )
    .await;
    Ok(dto)
}

async fn validate_upload_preconditions(
    state: &CounselingState,
    letter_id: Uuid,
    label: Option<String>,
) -> Result<Option<String>, AppError> {
    let clean_label = label.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    if let Some(ref val) = clean_label {
        check_len(val, "Label lampiran", 200)?;
    }
    let status = repo::queries::find_letter_status(&state.pool, letter_id).await?;
    if !status.can_edit_draft() {
        return Err(AppError::conflict(
            "LETTER_NOT_DRAFT",
            "Lampiran hanya dapat diunggah pada surat berstatus DRAFT",
        ));
    }
    Ok(clean_label)
}

pub(crate) async fn upload_attachment(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    letter_id: Uuid,
    cmd: UploadLetterAttachmentCommand,
) -> Result<LetterAttachmentDto, AppError> {
    let clean_label = validate_upload_preconditions(state, letter_id, cmd.label).await?;
    let attachment = store_attachment(
        state,
        OwnerModule::Letter,
        "letters",
        actor_uuid,
        &cmd.file_name,
        cmd.bytes,
        UploadPolicy::evidence(),
    )
    .await?;
    let att_id = attachment.id;
    let label = clean_label.unwrap_or_else(|| truncate_chars(&attachment.original_name, 200));
    let record = match repo::attachment_cmds::insert_uploaded_attachment(
        &state.pool,
        letter_id,
        attachment,
        &label,
        cmd.include_in_print,
        cmd.sort_order,
    )
    .await
    {
        Ok(res) => res,
        Err(err) => {
            let _ = delete_if_unreferenced(state, att_id).await;
            return Err(err);
        }
    };
    let dto = LetterAttachmentDto::from(record);
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter_attachment.uploaded",
        "counseling_letter_attachment",
        dto.id,
        Some(json!({ "letterId": letter_id, "attachmentId": dto.attachment.id })),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn update_attachment(
    state: &CounselingState,
    actor_user_id: &str,
    letter_id: Uuid,
    entry_id: Uuid,
    input: UpdateLetterAttachmentInput,
) -> Result<LetterAttachmentDto, AppError> {
    let validated = input.validate()?;
    let record = repo::attachment_cmds::update_letter_attachment(
        &state.pool,
        letter_id,
        entry_id,
        &validated,
    )
    .await?;
    let dto = LetterAttachmentDto::from(record);
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter_attachment.updated",
        "counseling_letter_attachment",
        dto.id,
        Some(json!({
            "letterId": letter_id,
            "label": dto.label,
            "includeInPrint": dto.include_in_print,
            "sortOrder": dto.sort_order,
        })),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn delete_attachment(
    state: &CounselingState,
    actor_user_id: &str,
    letter_id: Uuid,
    entry_id: Uuid,
) -> Result<(), AppError> {
    let attachment_id =
        repo::attachment_cmds::delete_letter_attachment(&state.pool, letter_id, entry_id).await?;
    let _ = delete_if_unreferenced(state, attachment_id).await;
    write_letter_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.letter_attachment.deleted",
        "counseling_letter_attachment",
        entry_id,
        Some(json!({ "letterId": letter_id, "attachmentId": attachment_id })),
    )
    .await;
    Ok(())
}
