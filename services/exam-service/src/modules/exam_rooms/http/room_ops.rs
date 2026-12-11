use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::dtos::{
    AssignSupervisorRequest, ExtendRoomTimeRequest, RecoveryReasonRequest, RecoverySessionDto,
    SeatFlagDto, SubstituteSupervisorRequest, SupervisorSlotDto,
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
    post,
    path = "/exam-rooms/{roomId}/seats/{studentId}/allow-late",
    tag = "Exam Rooms",
    summary = "Let one student start past the lateness tolerance",
    params(("roomId" = Uuid, Path), ("studentId" = Uuid, Path)),
    request_body = RecoveryReasonRequest,
    responses(
        (status = 201, body = ApiResponse<SeatFlagDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_allow_late_entry(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, student_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<RecoveryReasonRequest>,
) -> Result<ApiResponse<SeatFlagDto>, ExamError> {
    assert_any_permission(&user, ROOM_TECH_PERMS)?;
    let flag =
        use_cases::recovery::allow_late_entry(&state, &user, room_id, student_id, &req.reason)
            .await?;
    Ok(ApiResponse::created(flag))
}

#[utoipa::path(
    get,
    path = "/exam-rooms/{roomId}/supervisors",
    tag = "Exam Rooms",
    summary = "The supervisor slots of a room",
    params(("roomId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<SupervisorSlotDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_supervisors(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<SupervisorSlotDto>>, ExamError> {
    assert_any_permission(&user, ROOM_VIEW_PERMS)?;
    let slots = use_cases::supervisors::list_supervisors(&state, &user, room_id).await?;
    Ok(ApiResponse::ok(
        slots.into_iter().map(SupervisorSlotDto::from).collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/supervisors",
    tag = "Exam Rooms",
    summary = "Put a supervisor on duty for one slot",
    params(("roomId" = Uuid, Path)),
    request_body = AssignSupervisorRequest,
    responses(
        (status = 201, body = ApiResponse<SupervisorSlotDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_assign_supervisor(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
    Json(req): Json<AssignSupervisorRequest>,
) -> Result<ApiResponse<SupervisorSlotDto>, ExamError> {
    assert_permissions(&user, &["exam-events.manage"])?;
    let slot = use_cases::supervisors::assign_supervisor(&state, &user, room_id, req).await?;
    Ok(ApiResponse::created(SupervisorSlotDto::from(slot)))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/supervisors/{slotId}/substitute",
    tag = "Exam Rooms",
    summary = "Hand a supervisor slot to someone else, with reason",
    params(("roomId" = Uuid, Path), ("slotId" = Uuid, Path)),
    request_body = SubstituteSupervisorRequest,
    responses(
        (status = 201, body = ApiResponse<SupervisorSlotDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_substitute_supervisor(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((room_id, slot_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<SubstituteSupervisorRequest>,
) -> Result<ApiResponse<SupervisorSlotDto>, ExamError> {
    assert_any_permission(&user, ROOM_TECH_PERMS)?;
    let slot =
        use_cases::supervisors::substitute_supervisor(&state, &user, room_id, slot_id, req).await?;
    Ok(ApiResponse::created(SupervisorSlotDto::from(slot)))
}

#[utoipa::path(
    post,
    path = "/exam-rooms/{roomId}/extend-time",
    tag = "Exam Rooms",
    summary = "Add compensation minutes to every running session in a room",
    params(("roomId" = Uuid, Path)),
    request_body = ExtendRoomTimeRequest,
    responses(
        (status = 200, body = ApiResponse<Vec<RecoverySessionDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_extend_room_time(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(room_id): Path<Uuid>,
    Json(req): Json<ExtendRoomTimeRequest>,
) -> Result<ApiResponse<Vec<RecoverySessionDto>>, ExamError> {
    assert_any_permission(&user, ROOM_TECH_PERMS)?;
    let sessions = use_cases::recovery::extend_room_time(&state, &user, room_id, req).await?;
    Ok(ApiResponse::ok(
        sessions.into_iter().map(RecoverySessionDto::from).collect(),
    ))
}
