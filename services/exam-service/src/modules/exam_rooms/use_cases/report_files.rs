use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::ExamRoom;
use crate::modules::exam_rooms::domain::attendance_scope::{
    truncate_original_name, validate_report_upload,
};
use crate::modules::exam_rooms::domain::report_rules::assert_replaceable_status;
use crate::modules::exam_rooms::domain::reports::ExamRoomReportAttachment;
use crate::modules::exam_rooms::dtos::RoomReportDto;
use crate::modules::exam_rooms::repo;
use crate::shared::multipart::UploadedFilePart;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::report_context::{load_editable_context, load_report_context, report_audit_reason};
use super::report_view::get_room_report;
use super::{PERM_MANAGE_ALL, audit_mirror};

const MISSING_REPORT_FILE_MSG: &str = "Berkas berita acara wajib diunggah";

pub(crate) struct DownloadedReportFile {
    pub(crate) bytes: Vec<u8>,
    pub(crate) attachment: ExamRoomReportAttachment,
    pub(crate) room: ExamRoom,
}

pub(crate) async fn discard_object(state: &ExamState, key: &str) {
    if let Err(err) = state.storage.delete(key).await {
        tracing::warn!(storage_key = %key, error = %err, "failed best-effort S3 object delete");
    }
}

async fn upload_report_attachment(
    state: &ExamState,
    file: UploadedFilePart,
    actor_id: Uuid,
    now: DateTime<Utc>,
) -> Result<ExamRoomReportAttachment, ExamError> {
    let detected = validate_report_upload(&file.bytes, MISSING_REPORT_FILE_MSG)?;
    let size_bytes = i32::try_from(file.bytes.len())
        .map_err(|_| ExamError::payload_too_large("Ukuran berkas maksimal 10 MB"))?;
    let storage_key = format!("exam/room-reports/{}", Uuid::new_v4());
    state
        .storage
        .put(&storage_key, file.bytes, detected.mime_type.as_str())
        .await?;
    Ok(ExamRoomReportAttachment {
        storage_key,
        mime_type: detected.mime_type.as_str().to_owned(),
        size_bytes,
        original_name: truncate_original_name(&file.file_name),
        uploaded_by_id: actor_id,
        uploaded_at: now,
    })
}

pub(crate) async fn submit_room_report(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    file: UploadedFilePart,
    now: DateTime<Utc>,
) -> Result<RoomReportDto, ExamError> {
    let ctx = load_editable_context(&state.pool, user, room_id, slot_id, now).await?;
    let actor_id = user.user_uuid()?;
    let attachment = upload_report_attachment(state, file, actor_id, now).await?;
    let reason = report_audit_reason(&ctx.slot);
    let result = repo::report_files::submit_report_tx(
        &state.pool,
        ctx.report.id,
        ctx.room.id,
        actor_id,
        now,
        &attachment,
        &reason,
    )
    .await;
    let (submitted, previous_key) = match result {
        Ok(pair) => pair,
        Err(err) => {
            discard_object(state, &attachment.storage_key).await;
            return Err(err);
        }
    };
    if let Some(old_key) = previous_key
        && old_key != attachment.storage_key
    {
        discard_object(state, &old_key).await;
    }
    audit_mirror(
        state,
        actor_id,
        "exam.room_report.submit",
        "exam_room_report",
        submitted.id,
        json!({
            "roomId": ctx.room.id,
            "slotId": ctx.slot.id,
            "sizeBytes": attachment.size_bytes,
            "mimeType": attachment.mime_type,
        }),
    )
    .await;
    get_room_report(state, user, room_id, slot_id).await
}

pub(crate) async fn replace_room_report_file(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    file: UploadedFilePart,
    now: DateTime<Utc>,
) -> Result<RoomReportDto, ExamError> {
    if !has_permission(user, PERM_MANAGE_ALL) {
        return Err(ExamError::forbidden_code(
            "REPORT_FILE_FORBIDDEN",
            "Hanya koordinator yang boleh mengganti berkas berita acara",
        ));
    }
    let ctx = load_report_context(&state.pool, user, room_id, slot_id).await?;
    assert_replaceable_status(ctx.report.status)?;
    let actor_id = user.user_uuid()?;
    let attachment = upload_report_attachment(state, file, actor_id, now).await?;
    let reason = report_audit_reason(&ctx.slot);
    let result = repo::report_files::replace_report_attachment_tx(
        &state.pool,
        ctx.report.id,
        ctx.room.id,
        actor_id,
        &attachment,
        &reason,
    )
    .await;
    let (replaced, previous_key) = match result {
        Ok(pair) => pair,
        Err(err) => {
            discard_object(state, &attachment.storage_key).await;
            return Err(err);
        }
    };
    if let Some(old_key) = previous_key
        && old_key != attachment.storage_key
    {
        discard_object(state, &old_key).await;
    }
    audit_mirror(
        state,
        actor_id,
        "exam.room_report.replace_file",
        "exam_room_report",
        replaced.id,
        json!({
            "roomId": ctx.room.id,
            "slotId": ctx.slot.id,
            "sizeBytes": attachment.size_bytes,
            "mimeType": attachment.mime_type,
        }),
    )
    .await;
    get_room_report(state, user, room_id, slot_id).await
}

pub(crate) async fn download_room_report_file(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
) -> Result<DownloadedReportFile, ExamError> {
    let ctx = load_report_context(&state.pool, user, room_id, slot_id).await?;
    let attachment = ctx
        .report
        .attachment
        .ok_or_else(|| ExamError::not_found("Berkas berita acara belum diunggah"))?;
    let stored = state.storage.get(&attachment.storage_key).await?;
    Ok(DownloadedReportFile {
        bytes: stored.bytes,
        attachment,
        room: ctx.room,
    })
}
