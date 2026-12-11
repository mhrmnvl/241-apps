use axum::Json;
use axum::extract::{Path, State};
use jiff::Timestamp;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::dtos::{
    RecordRoomAbsenceRequest, RecordRoomFieldNoteRequest, RoomReportDto, UpdateRoomReportRequest,
};
use crate::modules::exam_rooms::use_cases;
use crate::state::ExamState;

const ROOM_VIEW_PERMS: &[&str] = &[
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.read-all",
    "exam-rooms.manage-all",
];

const ROOM_WRITE_PERMS: &[&str] = &[
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.manage-all",
];

#[utoipa::path(
    get,
    path = "/exam-rooms/{roomId}/reports/{slotId}",
    tag = "Exam Rooms",
    summary = "The Berita Acara of one supervisor slot, filled from the room",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<RoomReportDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_room_report(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<RoomReportDto>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let report = use_cases::report_view::get_room_report(&state, &user, room_id, slot_id).await?;
    Ok(ApiResponse::ok(report))
}

#[utoipa::path(
    put,
    path = "/exam-rooms/{roomId}/reports/{slotId}",
    tag = "Exam Rooms",
    summary = "Save the Berita Acara draft of one slot",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    request_body = UpdateRoomReportRequest,
    responses(
        (status = 200, body = ApiResponse<RoomReportDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_room_report(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateRoomReportRequest>,
) -> Result<ApiResponse<RoomReportDto>, ExamError> {
    assert_any_permission(&user, ROOM_WRITE_PERMS)?;
    let report = use_cases::report_write::save_room_report(
        &state,
        &user,
        room_id,
        slot_id,
        req,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::ok(report))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/reports/{slotId}/absences",
    tag = "Exam Rooms",
    summary = "Record why one student did not sit the exam",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    request_body = RecordRoomAbsenceRequest,
    responses(
        (status = 201, body = ApiResponse<RoomReportDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_record_room_absence(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<RecordRoomAbsenceRequest>,
) -> Result<ApiResponse<RoomReportDto>, ExamError> {
    assert_any_permission(&user, ROOM_WRITE_PERMS)?;
    let report = use_cases::report_entries::record_room_absence(
        &state,
        &user,
        room_id,
        slot_id,
        req,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(report))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/reports/{slotId}/field-notes",
    tag = "Exam Rooms",
    summary = "Record a field note against one student",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    request_body = RecordRoomFieldNoteRequest,
    responses(
        (status = 201, body = ApiResponse<RoomReportDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_record_room_field_note(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<RecordRoomFieldNoteRequest>,
) -> Result<ApiResponse<RoomReportDto>, ExamError> {
    assert_any_permission(&user, ROOM_WRITE_PERMS)?;
    let report = use_cases::report_entries::record_room_field_note(
        &state,
        &user,
        room_id,
        slot_id,
        req,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(report))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/reports/{slotId}/verify",
    tag = "Exam Rooms",
    summary = "Verify a submitted Berita Acara",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    responses(
        (status = 201, body = ApiResponse<RoomReportDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_verify_room_report(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<RoomReportDto>, ExamError> {
    let report = use_cases::report_write::verify_room_report(
        &state,
        &user,
        room_id,
        slot_id,
        Timestamp::now(),
    )
    .await?;
    Ok(ApiResponse::created(report))
}
