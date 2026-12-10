mod event_bulk;
mod events;
mod participant_numbers;
mod room_ops;
mod rooms;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::exam_rooms::domain::{ExamEventStatus, ExamSessionStatus, SessionAuditAction};
use crate::modules::exam_rooms::dtos::{
    AssignSeatsRequest, AssignSupervisorRequest, AuditLogDto, CreateExamEventRequest,
    CreateExamRoomRequest, ExamEventDto, ExamRoomDto, ExamRoomSeatInput, ExamRoomSeatResponseDto,
    ExtendRoomTimeRequest, GenerateRoomSlotsResponseDto, GenerateSeatRulesInput,
    GenerateSeatStudentInput, GenerateSeatsMode, GenerateSeatsRequest, GenerateSeatsResponseDto,
    GenerateSeatsRoomDto, IssueSemesterNumbersRequest, IssueSemesterNumbersResponseDto,
    LookupParticipantNumbersRequest, LookupParticipantNumbersResponseDto, ParticipantNumberItemDto,
    PrintPackDto, PrintPackEventDto, PrintPackRoomDto, PrintPackStudentDto, PrintPackSupervisorDto,
    PrintPackTechnicianDto, RecoveryReasonRequest, RecoverySessionDto, ResetCredentialsDto,
    ResetCredentialsItemDto, ResetCredentialsRequest, RoomAccessCodeDto, SeatFlagDto,
    SeatLayoutDto, SeatPlanSeatDto, SeatPlanStudentDto, SubstituteSupervisorRequest,
    SupervisorSlotDto, UpdateExamEventRequest, UpdateExamRoomRequest,
};
use crate::modules::exam_rooms::seat_generate::{SeatGender, SeatOrder};
use crate::modules::exam_rooms::seat_layout::SeatSide;
use crate::shared::policy::{ExamCategory, ExamType};
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        events::handle_list_events,
        events::handle_create_event,
        events::handle_get_event,
        events::handle_update_event,
        events::handle_list_event_rooms,
        events::handle_create_room,
        event_bulk::handle_get_print_pack,
        event_bulk::handle_reset_credentials,
        event_bulk::handle_generate_seats,
        event_bulk::handle_generate_supervisor_slots,
        rooms::handle_update_room,
        rooms::handle_get_access_code,
        rooms::handle_rotate_token,
        rooms::handle_list_audit_logs,
        rooms::handle_list_seats,
        rooms::handle_assign_seats,
        room_ops::handle_allow_late_entry,
        room_ops::handle_list_supervisors,
        room_ops::handle_assign_supervisor,
        room_ops::handle_substitute_supervisor,
        room_ops::handle_extend_room_time,
        participant_numbers::handle_issue_participant_numbers,
        participant_numbers::handle_lookup_participant_numbers
    ),
    components(schemas(
        ExamType,
        ExamCategory,
        ExamEventStatus,
        ExamSessionStatus,
        SessionAuditAction,
        SeatGender,
        SeatOrder,
        SeatSide,
        GenerateSeatsMode,
        CreateExamEventRequest,
        UpdateExamEventRequest,
        ExamEventDto,
        CreateExamRoomRequest,
        UpdateExamRoomRequest,
        ExamRoomDto,
        ExamRoomSeatInput,
        ExamRoomSeatResponseDto,
        AssignSeatsRequest,
        RoomAccessCodeDto,
        GenerateSeatStudentInput,
        GenerateSeatRulesInput,
        GenerateSeatsRequest,
        SeatPlanStudentDto,
        SeatPlanSeatDto,
        SeatLayoutDto,
        GenerateSeatsRoomDto,
        GenerateSeatsResponseDto,
        GenerateRoomSlotsResponseDto,
        PrintPackStudentDto,
        PrintPackTechnicianDto,
        PrintPackSupervisorDto,
        PrintPackRoomDto,
        PrintPackEventDto,
        PrintPackDto,
        ResetCredentialsRequest,
        ResetCredentialsItemDto,
        ResetCredentialsDto,
        RecoveryReasonRequest,
        ExtendRoomTimeRequest,
        RecoverySessionDto,
        SeatFlagDto,
        AssignSupervisorRequest,
        SubstituteSupervisorRequest,
        AuditLogDto,
        SupervisorSlotDto,
        IssueSemesterNumbersRequest,
        IssueSemesterNumbersResponseDto,
        LookupParticipantNumbersRequest,
        ParticipantNumberItemDto,
        LookupParticipantNumbersResponseDto
    ))
)]
pub struct ExamRoomsApi;

pub fn events_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-events",
            get(events::handle_list_events).post(events::handle_create_event),
        )
        .route(
            "/exam-events/{id}",
            get(events::handle_get_event).patch(events::handle_update_event),
        )
        .route(
            "/exam-events/{id}/rooms",
            get(events::handle_list_event_rooms).post(events::handle_create_room),
        )
}

pub fn rooms_router() -> Router<ExamState> {
    Router::new()
        .route("/exam-rooms/{roomId}", patch(rooms::handle_update_room))
        .route(
            "/exam-rooms/{roomId}/access-code",
            get(rooms::handle_get_access_code),
        )
        .route(
            "/exam-rooms/{roomId}/rotate-token",
            post(rooms::handle_rotate_token),
        )
        .route(
            "/exam-rooms/{roomId}/audit-logs",
            get(rooms::handle_list_audit_logs),
        )
        .route(
            "/exam-rooms/{roomId}/seats",
            get(rooms::handle_list_seats).post(rooms::handle_assign_seats),
        )
        .route(
            "/exam-rooms/{roomId}/seats/{studentId}/allow-late",
            post(room_ops::handle_allow_late_entry),
        )
        .route(
            "/exam-rooms/{roomId}/supervisors",
            get(room_ops::handle_list_supervisors).post(room_ops::handle_assign_supervisor),
        )
        .route(
            "/exam-rooms/{roomId}/supervisors/{slotId}/substitute",
            post(room_ops::handle_substitute_supervisor),
        )
        .route(
            "/exam-rooms/{roomId}/extend-time",
            post(room_ops::handle_extend_room_time),
        )
}

pub fn bulk_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-events/{id}/print-pack",
            get(event_bulk::handle_get_print_pack),
        )
        .route(
            "/exam-events/{id}/credentials/reset",
            post(event_bulk::handle_reset_credentials),
        )
        .route(
            "/exam-events/{id}/seats/generate",
            post(event_bulk::handle_generate_seats),
        )
        .route(
            "/exam-events/{id}/supervisor-slots/generate",
            post(event_bulk::handle_generate_supervisor_slots),
        )
        .route(
            "/exam-participant-numbers/issue",
            post(participant_numbers::handle_issue_participant_numbers),
        )
}

pub fn participant_numbers_router() -> Router<ExamState> {
    Router::new().route(
        "/exam-participant-numbers/lookup",
        post(participant_numbers::handle_lookup_participant_numbers),
    )
}
