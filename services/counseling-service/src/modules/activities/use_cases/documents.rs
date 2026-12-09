use platform_core::error::AppError;
use platform_core::storage::UploadPolicy;
use serde_json::json;
use uuid::Uuid;

use crate::modules::activities::domain::{ActivityDocType, check_len, require_text, trim_opt};
use crate::modules::activities::repo;
use crate::modules::activities::repo::documents::NewActivityDocument;
use crate::modules::activities::use_cases::{ActivityDocumentDto, write_activity_audit};
use crate::modules::attachments::{OwnerModule, delete_if_unreferenced, store_attachment};
use crate::state::CounselingState;

pub(crate) struct UploadActivityDocumentCommand {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub doc_type: ActivityDocType,
    pub title: String,
    pub notes: Option<String>,
    pub sort_order: i32,
}

async fn insert_or_cleanup(
    state: &CounselingState,
    activity_id: Uuid,
    attachment: crate::modules::attachments::AttachmentRecord,
    doc_type: ActivityDocType,
    title: &str,
    notes: Option<&str>,
    sort_order: i32,
) -> Result<ActivityDocumentDto, AppError> {
    let attachment_id = attachment.id;
    match repo::documents::insert_document_with_lock(
        &state.pool,
        NewActivityDocument {
            activity_id,
            attachment,
            doc_type,
            title,
            notes,
            sort_order,
        },
    )
    .await
    {
        Ok(record) => Ok(ActivityDocumentDto::from(record)),
        Err(err) => {
            let _ = delete_if_unreferenced(state, attachment_id).await;
            Err(err)
        }
    }
}

pub(crate) async fn upload(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    activity_id: Uuid,
    cmd: UploadActivityDocumentCommand,
) -> Result<ActivityDocumentDto, AppError> {
    let title = require_text(&cmd.title, "Judul dokumen", 200)?;
    let notes = trim_opt(cmd.notes);
    if let Some(ref value) = notes {
        check_len(value, "Catatan dokumen", 300)?;
    }
    repo::activities::ensure_active_activity_exists(&state.pool, activity_id).await?;
    let attachment = store_attachment(
        state,
        OwnerModule::Activity,
        "activities",
        actor_uuid,
        &cmd.file_name,
        cmd.bytes,
        UploadPolicy::evidence(),
    )
    .await?;
    let dto = insert_or_cleanup(
        state,
        activity_id,
        attachment,
        cmd.doc_type,
        &title,
        notes.as_deref(),
        cmd.sort_order,
    )
    .await?;
    write_activity_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.activity_document.uploaded",
        "activity_document",
        dto.id,
        Some(json!({
            "activityId": activity_id,
            "attachmentId": dto.attachment.id,
            "docType": dto.doc_type,
            "originalName": dto.attachment.original_name,
        })),
    )
    .await;
    Ok(dto)
}

pub(crate) async fn delete(
    state: &CounselingState,
    actor_user_id: &str,
    activity_id: Uuid,
    doc_id: Uuid,
) -> Result<(), AppError> {
    let attachment_id =
        repo::documents::delete_document_returning_attachment(&state.pool, activity_id, doc_id)
            .await?;
    let storage_deleted = delete_if_unreferenced(state, attachment_id).await?;
    write_activity_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.activity_document.deleted",
        "activity_document",
        doc_id,
        Some(json!({
            "activityId": activity_id,
            "attachmentId": attachment_id,
            "storageDeleted": storage_deleted,
        })),
    )
    .await;
    Ok(())
}
