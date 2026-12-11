use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::dtos::{
    AssignSeatsRequest, AuditLogDto, ExamRoomDto, ExamRoomSeatResponseDto, RecoveryReasonRequest,
    RoomAccessCodeDto, UpdateExamRoomRequest,
};
use crate::modules::exam_rooms::use_cases;
use crate::state::ExamState;

const ROOM_VIEW_PERMS: &[&str] = &[
    "exam-rooms.supervise",
    "exam-rooms.technician",
    "exam-rooms.read-all",
    "exam-rooms.manage-all",
];

const ROOM_TECH_PERMS: &[&str] = &["exam-rooms.technician", "exam-rooms.manage-all"];

#[utoipa::path(
    patch,
    path = "/exam-rooms/{roomId}",
    tag = "Exam Rooms",
    summary = "Change a room",
    params(("roomId" = Uuid, Path)),
    request_body = UpdateExamRoomRequest,
    responses(
        (status = 200, body = ApiResponse<ExamRoomDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_room(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
    Json(req): Json<UpdateExamRoomRequest>,
) -> Result<ApiResponse<ExamRoomDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let updated = use_cases::rooms::update_room(&state, room_id, req).await?;
    Ok(ApiResponse::ok(ExamRoomDto::from(updated)))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/{roomId}/access-code",
    operation_id = "get_room_access_code",
    tag = "Exam Rooms",
    summary = "The rotating token students type to enter this room",
    params(("roomId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<RoomAccessCodeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_access_code(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
) -> Result<ApiResponse<RoomAccessCodeDto>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let code = use_cases::room_tokens::get_room_access_code(&state, &user, room_id).await?;
    Ok(ApiResponse::ok(code))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/rotate-token",
    operation_id = "rotate_room_token",
    tag = "Exam Rooms",
    summary = "Invalidate the current room token and hand out the next one",
    params(("roomId" = Uuid, Path)),
    request_body = RecoveryReasonRequest,
    responses(
        (status = 201, body = ApiResponse<RoomAccessCodeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rotate_token(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<RoomAccessCodeDto>, ExamError> {
    assert_any_permission(&user, ROOM_TECH_PERMS)?;
    let code =
        use_cases::room_tokens::rotate_room_token(&state, &user, room_id, &req.reason).await?;
    Ok(ApiResponse::created(code))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/{roomId}/audit-logs",
    tag = "Exam Rooms",
    summary = "The recovery actions taken in this room",
    params(("roomId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<AuditLogDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_audit_logs(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<AuditLogDto>>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let logs = use_cases::rooms::list_room_audit_logs(&state, &user, room_id).await?;
    Ok(ApiResponse::ok(
        logs.into_iter().map(AuditLogDto::from).collect(),
    ))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/{roomId}/seats",
    tag = "Exam Rooms",
    summary = "The students seated in this room",
    params(("roomId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<ExamRoomSeatResponseDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_seats(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<ExamRoomSeatResponseDto>>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let seats = use_cases::room_seats::list_room_seats(&state, &user, room_id).await?;
    Ok(ApiResponse::ok(
        seats
            .into_iter()
            .map(ExamRoomSeatResponseDto::from)
            .collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/seats",
    tag = "Exam Rooms",
    summary = "Seat one student in this room",
    params(("roomId" = Uuid, Path)),
    request_body = AssignSeatsRequest,
    responses(
        (status = 201, body = ApiResponse<Vec<ExamRoomSeatResponseDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_assign_seats(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
    Json(req): Json<AssignSeatsRequest>,
) -> Result<ApiResponse<Vec<ExamRoomSeatResponseDto>>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let seats = use_cases::room_seats::assign_or_distribute_seats(&state, room_id, req).await?;
    Ok(ApiResponse::created(
        seats
            .into_iter()
            .map(ExamRoomSeatResponseDto::from)
            .collect(),
    ))
}
