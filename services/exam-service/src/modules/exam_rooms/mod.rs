pub mod domain;
pub mod dtos;
mod http;
mod repo;
mod seat_apportion;
mod seat_balance;
pub mod seat_generate;
mod seat_grid;
mod seat_improve;
pub mod seat_layout;
mod seat_types;
mod use_cases;

pub use domain::{
    AssignSeatInput, ExamEvent, ExamEventEdit, ExamEventStatus, ExamRoom, ExamRoomEdit,
    ExamRoomSeat, ExamRoomSupervisor, ExamSessionAuditLog, ExamSessionStatus, NewExamEvent,
    NewExamRoom, NewExamRoomSeat, NewExamSessionAuditLog, RecoverySession, SessionAuditAction,
    assert_extra_minutes, assert_recovery_reason, assert_total_extra_minutes,
    interleave_by_classroom, past_end_limit, room_scope,
};
pub use dtos::{
    AssignSeatsRequest, AssignSupervisorRequest, AuditLogDto, CreateExamEventRequest,
    CreateExamRoomRequest, ExamEventDto, ExamEventQuery, ExamRoomDto, ExamRoomSeatInput,
    ExamRoomSeatResponseDto, ExtendRoomTimeRequest, GenerateRoomSlotsResponseDto,
    GenerateSeatRulesInput, GenerateSeatStudentInput, GenerateSeatsMode, GenerateSeatsRequest,
    GenerateSeatsResponseDto, GenerateSeatsRoomDto, IssueSemesterNumbersRequest,
    IssueSemesterNumbersResponseDto, LookupParticipantNumbersRequest,
    LookupParticipantNumbersResponseDto, NullablePatch, ParticipantNumberItemDto, PrintPackDto,
    PrintPackEventDto, PrintPackQuery, PrintPackRoomDto, PrintPackStudentDto,
    PrintPackSupervisorDto, PrintPackTechnicianDto, RecoveryReasonRequest, RecoverySessionDto,
    ResetCredentialsDto, ResetCredentialsItemDto, ResetCredentialsRequest, RoomAccessCodeDto,
    SeatFlagDto, SeatLayoutDto, SeatPlanSeatDto, SeatPlanStudentDto, SubstituteSupervisorRequest,
    SupervisorSlotDto, UpdateExamEventRequest, UpdateExamRoomRequest,
};
pub use http::{
    ExamRoomsApi, bulk_router, events_router, participant_numbers_router, rooms_router,
};
pub use seat_generate::{
    PlanRoom, PlanStudent, PlannedSeat, SeatGender, SeatOrder, SeatPlan, SeatRules,
    assert_can_replace_seats, generate_seat_plan, generate_seat_plan_with_layouts,
};
pub use seat_layout::{SeatLayout, SeatPosition, SeatSide, desk_of, layout_of, position_of};
pub use use_cases::{
    PERM_EVENTS_MANAGE, PERM_EVENTS_READ, PERM_MANAGE_ALL, PERM_READ_ALL, PERM_SUPERVISE,
    PERM_TECHNICIAN, RoomAccessService, find_room_by_id, find_seat, visible_rooms,
    write_session_audit_log,
};
