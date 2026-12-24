use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::storage::{delete_or_log, upload_guard::file_too_large};
use serde_json::json;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::attendance_scope::{
    AttendanceFile, AttendanceKind, NewAttendanceFile, is_calendar_day, truncate_original_name,
    validate_report_upload, wib_day,
};
use crate::modules::exam_rooms::repo;
use crate::shared::multipart::UploadedFilePart;
use crate::shared::upload_magic::REPORT_FILE_MAX_BYTES;
use crate::state::ExamState;

use super::audit_mirror;

pub(crate) struct AttendanceUploadInput {
    pub(crate) kind: AttendanceKind,
    pub(crate) day: String,
    pub(crate) room_id: Option<Uuid>,
    pub(crate) slot_id: Option<Uuid>,
    pub(crate) file: UploadedFilePart,
}

pub(crate) struct DownloadedAttendanceFile {
    pub(crate) bytes: Vec<u8>,
    pub(crate) file: AttendanceFile,
    pub(crate) room_code: Option<String>,
}

async fn assert_event_exists(state: &ExamState, event_id: Uuid) -> Result<(), AppError> {
    if repo::events::find_event_by_id(&state.pool, event_id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("EXAM_EVENT_NOT_FOUND"));
    }
    Ok(())
}

async fn validate_supervisor_day(
    state: &ExamState,
    event_id: Uuid,
    day: &str,
) -> Result<(), AppError> {
    let rooms = repo::rooms::list_rooms_by_event(&state.pool, event_id).await?;
    let room_ids: Vec<Uuid> = rooms.into_iter().map(|r| r.id).collect();
    let slots = repo::supervisors::list_supervisors_for_rooms(&state.pool, &room_ids).await?;
    if slots.iter().any(|s| wib_day(s.starts_at) == day) {
        return Ok(());
    }
    Err(AppError::bad_request("NO_SUPERVISION_ON_DATE"))
}

async fn validate_scope(
    state: &ExamState,
    event_id: Uuid,
    input: &AttendanceUploadInput,
) -> Result<(Option<Uuid>, Option<Uuid>), AppError> {
    if !is_calendar_day(&input.day) {
        return Err(AppError::bad_request("INVALID_DATE"));
    }
    if input.kind == AttendanceKind::Supervisor {
        if input.room_id.is_some() || input.slot_id.is_some() {
            return Err(AppError::bad_request("SUPERVISOR_ATTENDANCE_PER_DAY"));
        }
        validate_supervisor_day(state, event_id, &input.day).await?;
        return Ok((None, None));
    }
    let room_id = input
        .room_id
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "room"))?;
    let room = repo::rooms::find_room_by_id(&state.pool, room_id)
        .await?
        .filter(|r| r.event_id == event_id)
        .ok_or_else(|| AppError::not_found("ROOM_NOT_IN_EVENT"))?;
    if input.kind == AttendanceKind::Technician {
        if input.slot_id.is_some() {
            return Err(AppError::bad_request("TECHNICIAN_ATTENDANCE_PER_ROOM_DAY"));
        }
        return Ok((Some(room.id), None));
    }
    let slot_id = input
        .slot_id
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "supervisionTime"))?;
    let slot = repo::supervisor_queries::find_supervisor_by_id(&state.pool, slot_id)
        .await?
        .filter(|s| s.room_id == room.id)
        .ok_or_else(|| AppError::not_found("SUPERVISION_SLOT_NOT_FOUND"))?;
    if wib_day(slot.starts_at) != input.day {
        return Err(AppError::bad_request("DATE_NOT_ON_SUPERVISION_SLOT"));
    }
    Ok((Some(room.id), Some(slot.id)))
}

async fn mirror_attendance_upload(state: &ExamState, saved: &AttendanceFile) {
    audit_mirror(
        state,
        saved.uploaded_by_id,
        "exam.attendance_file.upload",
        "exam_attendance_file",
        saved.id,
        json!({
            "eventId": saved.event_id,
            "kind": saved.kind.as_str(),
            "day": saved.day,
            "sizeBytes": saved.size_bytes,
            "mimeType": saved.mime_type,
        }),
    )
    .await;
}

pub(crate) async fn upload_attendance_file(
    state: &ExamState,
    event_id: Uuid,
    actor_id: Uuid,
    input: AttendanceUploadInput,
    now: Timestamp,
) -> Result<AttendanceFile, AppError> {
    assert_event_exists(state, event_id).await?;
    let (room_id, slot_id) = validate_scope(state, event_id, &input).await?;
    let detected = validate_report_upload(&input.file.bytes)?;
    let size_bytes =
        i32::try_from(input.file.bytes.len()).map_err(|_| file_too_large(REPORT_FILE_MAX_BYTES))?;
    let storage_key = format!("exam/attendance/{}", Uuid::new_v4());
    state
        .storage
        .put(&storage_key, input.file.bytes, detected.mime_type.as_str())
        .await?;
    let record = NewAttendanceFile {
        event_id,
        kind: input.kind,
        room_id,
        slot_id,
        day: input.day,
        storage_key: storage_key.clone(),
        mime_type: detected.mime_type.as_str().to_owned(),
        size_bytes,
        original_name: truncate_original_name(&input.file.file_name),
        uploaded_by_id: actor_id,
        uploaded_at: now,
    };
    let (saved, previous) =
        match repo::attendance_files::upsert_attendance_file_with_audit(&state.pool, &record).await
        {
            Ok(pair) => pair,
            Err(err) => {
                delete_or_log(
                    state.storage.as_ref(),
                    &storage_key,
                    "replaced or unsaved attendance file",
                )
                .await;
                return Err(err);
            }
        };
    if let Some(prev) = previous
        && prev.storage_key != storage_key
    {
        delete_or_log(
            state.storage.as_ref(),
            &prev.storage_key,
            "replaced or unsaved attendance file",
        )
        .await;
    }
    mirror_attendance_upload(state, &saved).await;
    Ok(saved)
}

pub(crate) async fn list_attendance_files(
    state: &ExamState,
    event_id: Uuid,
    kind: Option<AttendanceKind>,
    day: Option<&str>,
) -> Result<Vec<AttendanceFile>, AppError> {
    assert_event_exists(state, event_id).await?;
    if let Some(d) = day
        && !is_calendar_day(d)
    {
        return Err(AppError::bad_request("INVALID_DATE"));
    }
    repo::attendance_files::list_attendance_files(&state.pool, event_id, kind, day).await
}

pub(crate) async fn download_attendance_file(
    state: &ExamState,
    event_id: Uuid,
    file_id: Uuid,
) -> Result<DownloadedAttendanceFile, AppError> {
    let file = repo::attendance_files::find_attendance_file_by_id(&state.pool, event_id, file_id)
        .await?
        .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))?;
    let room_code = match file.room_id {
        Some(rid) => repo::rooms::find_room_by_id(&state.pool, rid)
            .await?
            .map(|r| r.code),
        None => None,
    };
    let stored = state.storage.get(&file.storage_key).await?;
    Ok(DownloadedAttendanceFile {
        bytes: stored.bytes,
        file,
        room_code,
    })
}
