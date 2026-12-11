use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::attendance_scope::{
    AttendanceFile, AttendanceKind, NewAttendanceFile, is_calendar_day, truncate_original_name,
    validate_report_upload, wib_day,
};
use crate::modules::exam_rooms::repo;
use crate::shared::multipart::UploadedFilePart;
use crate::state::ExamState;

use super::audit_mirror;
use super::report_files::discard_object;

const MISSING_ATTENDANCE_FILE_MSG: &str = "Berkas daftar hadir wajib diunggah";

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

async fn assert_event_exists(state: &ExamState, event_id: Uuid) -> Result<(), ExamError> {
    if repo::events::find_event_by_id(&state.pool, event_id)
        .await?
        .is_none()
    {
        return Err(ExamError::not_found("Acara ujian tidak ditemukan"));
    }
    Ok(())
}

async fn validate_supervisor_day(
    state: &ExamState,
    event_id: Uuid,
    day: &str,
) -> Result<(), ExamError> {
    let rooms = repo::rooms::list_rooms_by_event(&state.pool, event_id).await?;
    let room_ids: Vec<Uuid> = rooms.into_iter().map(|r| r.id).collect();
    let slots = repo::supervisors::list_supervisors_for_rooms(&state.pool, &room_ids).await?;
    if slots.iter().any(|s| wib_day(s.starts_at) == day) {
        return Ok(());
    }
    Err(ExamError::bad_request(
        "Tidak ada jadwal pengawasan pada tanggal ini",
    ))
}

async fn validate_scope(
    state: &ExamState,
    event_id: Uuid,
    input: &AttendanceUploadInput,
) -> Result<(Option<Uuid>, Option<Uuid>), ExamError> {
    if !is_calendar_day(&input.day) {
        return Err(ExamError::bad_request("Tanggal harus berformat YYYY-MM-DD"));
    }
    if input.kind == AttendanceKind::Supervisor {
        if input.room_id.is_some() || input.slot_id.is_some() {
            return Err(ExamError::bad_request(
                "Daftar hadir pengawas hanya per hari, tanpa ruang dan jam",
            ));
        }
        validate_supervisor_day(state, event_id, &input.day).await?;
        return Ok((None, None));
    }
    let room_id = input
        .room_id
        .ok_or_else(|| ExamError::bad_request("Ruang wajib diisi"))?;
    let room = repo::rooms::find_room_by_id(&state.pool, room_id)
        .await?
        .filter(|r| r.event_id == event_id)
        .ok_or_else(|| ExamError::not_found("Ruang tidak ditemukan di acara ini"))?;
    if input.kind == AttendanceKind::Technician {
        if input.slot_id.is_some() {
            return Err(ExamError::bad_request(
                "Daftar hadir teknisi hanya per ruang dan hari, tanpa jam",
            ));
        }
        return Ok((Some(room.id), None));
    }
    let slot_id = input
        .slot_id
        .ok_or_else(|| ExamError::bad_request("Jam pengawasan wajib diisi"))?;
    let slot = repo::supervisor_queries::find_supervisor_by_id(&state.pool, slot_id)
        .await?
        .filter(|s| s.room_id == room.id)
        .ok_or_else(|| ExamError::not_found("Jadwal pengawasan tidak ditemukan"))?;
    if wib_day(slot.starts_at) != input.day {
        return Err(ExamError::bad_request(
            "Tanggal tidak sesuai dengan jadwal pengawasan",
        ));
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
    now: DateTime<Utc>,
) -> Result<AttendanceFile, ExamError> {
    assert_event_exists(state, event_id).await?;
    let (room_id, slot_id) = validate_scope(state, event_id, &input).await?;
    let detected = validate_report_upload(&input.file.bytes, MISSING_ATTENDANCE_FILE_MSG)?;
    let size_bytes = i32::try_from(input.file.bytes.len())
        .map_err(|_| ExamError::payload_too_large("Ukuran berkas maksimal 10 MB"))?;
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
                discard_object(state, &storage_key).await;
                return Err(err);
            }
        };
    if let Some(prev) = previous
        && prev.storage_key != storage_key
    {
        discard_object(state, &prev.storage_key).await;
    }
    mirror_attendance_upload(state, &saved).await;
    Ok(saved)
}

pub(crate) async fn list_attendance_files(
    state: &ExamState,
    event_id: Uuid,
    kind: Option<AttendanceKind>,
    day: Option<&str>,
) -> Result<Vec<AttendanceFile>, ExamError> {
    assert_event_exists(state, event_id).await?;
    if let Some(d) = day
        && !is_calendar_day(d)
    {
        return Err(ExamError::bad_request("Tanggal harus berformat YYYY-MM-DD"));
    }
    repo::attendance_files::list_attendance_files(&state.pool, event_id, kind, day).await
}

pub(crate) async fn download_attendance_file(
    state: &ExamState,
    event_id: Uuid,
    file_id: Uuid,
) -> Result<DownloadedAttendanceFile, ExamError> {
    let file = repo::attendance_files::find_attendance_file_by_id(&state.pool, event_id, file_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Berkas tidak ditemukan"))?;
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
