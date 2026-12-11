use std::collections::HashMap;
use std::str::FromStr;

use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, Query, State};
use axum::response::Response;
use jiff::Timestamp;
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::attendance_scope::{AttendanceKind, attendance_file_name};
use crate::modules::exam_rooms::dtos::{
    AttendanceFileDto, AttendanceListQuery, AttendanceUploadForm,
};
use crate::modules::exam_rooms::use_cases;
use crate::modules::exam_rooms::use_cases::attendance_files::AttendanceUploadInput;
use crate::shared::multipart::extract_file_and_fields;
use crate::shared::upload_magic::{REPORT_FILE_MAX_BYTES, extension_of_mime};
use crate::state::ExamState;

use super::report_files::{attachment_response, map_upload_rejection};

const ATTENDANCE_TOO_LARGE_MSG: &str = "Ukuran berkas maksimal 10 MB";
const ATTENDANCE_REQUIRED_MSG: &str = "Berkas daftar hadir wajib diunggah";
const ATTENDANCE_READ_PERMS: &[&str] = &["exam-events.manage", "exam-events.read"];

fn parse_optional_uuid(
    fields: &HashMap<String, String>,
    key: &str,
) -> Result<Option<Uuid>, ExamError> {
    let Some(raw) = fields.get(key) else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let id = Uuid::parse_str(trimmed)
        .map_err(|_| ExamError::bad_request(format!("Parameter {key} harus berupa UUID")))?;
    Ok(Some(id))
}

#[utoipa::path(
    put,
    path = "/exam-events/{id}/attendance-files",
    tag = "Exam Attendance Files",
    summary = "Upload or replace a signed attendance sheet scan (PDF, JPG or PNG, 10 MB)",
    params(("id" = Uuid, Path)),
    request_body(content = AttendanceUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<AttendanceFileDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_attendance_file(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(event_id): Path<Uuid>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<AttendanceFileDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let actor_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_upload_rejection(&err))?;
    let (file, fields) = extract_file_and_fields(
        multipart,
        REPORT_FILE_MAX_BYTES,
        ATTENDANCE_TOO_LARGE_MSG,
        ATTENDANCE_REQUIRED_MSG,
    )
    .await?;
    let kind_raw = fields
        .get("kind")
        .ok_or_else(|| ExamError::bad_request("Jenis daftar hadir wajib diisi"))?;
    let kind = AttendanceKind::from_str(kind_raw.trim())?;
    let day = fields
        .get("day")
        .map(|d| d.trim().to_owned())
        .filter(|d| !d.is_empty())
        .ok_or_else(|| ExamError::bad_request("Tanggal harus berformat YYYY-MM-DD"))?;
    let room_id = parse_optional_uuid(&fields, "roomId")?;
    let slot_id = parse_optional_uuid(&fields, "slotId")?;
    let saved = use_cases::attendance_files::upload_attendance_file(
        &state,
        event_id,
        actor_id,
        AttendanceUploadInput {
            kind,
            day,
            room_id,
            slot_id,
            file,
        },
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::ok(AttendanceFileDto::from(saved)))
}

#[utoipa::path(
    get,
    path = "/exam-events/{id}/attendance-files",
    tag = "Exam Attendance Files",
    summary = "The uploaded attendance sheets of an event",
    params(("id" = Uuid, Path), AttendanceListQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AttendanceFileDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_attendance_files(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(event_id): Path<Uuid>,
    Query(query): Query<AttendanceListQuery>,
) -> Result<ApiResponse<Vec<AttendanceFileDto>>, ExamError> {
    assert_any_permission(&user, ATTENDANCE_READ_PERMS)?;
    let rows = use_cases::attendance_files::list_attendance_files(
        &state,
        event_id,
        query.kind,
        query.day.as_deref(),
    )
    .await?;
    Ok(ApiResponse::ok(
        rows.into_iter().map(AttendanceFileDto::from).collect(),
    ))
}

#[utoipa::path(
    get,
    path = "/exam-events/{id}/attendance-files/{fileId}",
    tag = "Exam Attendance Files",
    summary = "Download an uploaded attendance sheet",
    params(("id" = Uuid, Path), ("fileId" = Uuid, Path)),
    responses(
        (status = 200, description = "The file bytes, always as an attachment", content_type = "application/pdf"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_attendance_file(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((event_id, file_id)): Path<(Uuid, Uuid)>,
) -> Result<Response, ExamError> {
    assert_any_permission(&user, ATTENDANCE_READ_PERMS)?;
    let downloaded =
        use_cases::attendance_files::download_attendance_file(&state, event_id, file_id).await?;
    let ext = extension_of_mime(&downloaded.file.mime_type);
    let filename = attendance_file_name(
        downloaded.file.kind,
        downloaded.room_code.as_deref(),
        downloaded.file.uploaded_at,
        ext,
    );
    Ok(attachment_response(
        downloaded.bytes,
        &downloaded.file.mime_type,
        &filename,
    ))
}
