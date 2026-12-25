use axum::body::Body;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::UploadFileForm;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::attendance_scope::report_file_name;
use crate::modules::exam_rooms::dto::RoomReportDto;
use crate::modules::exam_rooms::use_cases;
use crate::modules::exam_rooms::use_cases::PERM_MANAGE_ALL;
use crate::shared::multipart::extract_single_file;
use crate::shared::teacher_scope::has_permission;
use crate::shared::upload_magic::{REPORT_FILE_MAX_BYTES, extension_of_mime};
use crate::state::ExamState;

const ROOM_VIEW_PERMS: &[&str] = &[
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.read-all",
    "exam-rooms.manage-all",
];

const ROOM_SUBMIT_PERMS: &[&str] = &["exam-rooms.supervise", "exam-rooms.manage-all"];

pub(crate) fn attachment_response(bytes: Vec<u8>, mime_type: &str, filename: &str) -> Response {
    let content_type = HeaderValue::from_str(mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let content_length = HeaderValue::from(bytes.len());
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"));
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, content_type),
            (CONTENT_LENGTH, content_length),
            (CONTENT_DISPOSITION, disposition),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(bytes),
    )
        .into_response()
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/reports/{slotId}/submit",
    tag = "Exam Rooms",
    summary = "Hand the signed, scanned Berita Acara in (PDF, JPG or PNG, 10 MB) and lock it",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<RoomReportDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_room_report(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<RoomReportDto>, AppError> {
    assert_any_permission(&user, ROOM_SUBMIT_PERMS)?;
    let file = extract_single_file(multipart, REPORT_FILE_MAX_BYTES).await?;
    let report = use_cases::report_files::submit_room_report(
        &state,
        &user,
        room_id,
        slot_id,
        file,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(report))
}

#[utoipa::path(
    put,
    path = "/exam-rooms/{roomId}/reports/{slotId}/file",
    tag = "Exam Rooms",
    summary = "Replace the file of a submitted Berita Acara",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    request_body(content = UploadFileForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<RoomReportDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_replace_room_report_file(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<RoomReportDto>, AppError> {
    if !has_permission(&user, PERM_MANAGE_ALL) {
        return Err(AppError::forbidden("REPORT_FILE_FORBIDDEN"));
    }
    let file = extract_single_file(multipart, REPORT_FILE_MAX_BYTES).await?;
    let report = use_cases::report_files::replace_room_report_file(
        &state,
        &user,
        room_id,
        slot_id,
        file,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::ok(report))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/{roomId}/reports/{slotId}/file",
    tag = "Exam Rooms",
    summary = "Download the file of a submitted Berita Acara",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    responses(
        (status = 200, description = "The file bytes, always as an attachment", content_type = "application/pdf"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_room_report_file(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
) -> Result<Response, AppError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let downloaded =
        use_cases::report_files::download_room_report_file(&state, &user, room_id, slot_id).await?;
    let ext = extension_of_mime(&downloaded.attachment.mime_type);
    let filename = report_file_name(
        &downloaded.room.code,
        downloaded.attachment.uploaded_at,
        ext,
    );
    Ok(attachment_response(
        downloaded.bytes,
        &downloaded.attachment.mime_type,
        &filename,
    ))
}
