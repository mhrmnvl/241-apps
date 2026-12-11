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

pub use domain::attendance_scope::{
    AttendanceFile, AttendanceKind, AttendanceScope, NewAttendanceFile, attendance_file_name,
    attendance_scope_key, is_calendar_day, local_day_range, report_file_name, sanitize_room_code,
    truncate_original_name, validate_report_upload, wib_day,
};
pub use domain::monitor::{
    ExamRoomActivityRef, MONITOR_DEFAULT_LIMIT, MONITOR_MAX_LIMIT, MONITOR_MIN_LIMIT,
    MONITOR_STALE_MS, MonitorSessionRecord, MonitorStatus, SessionEventSummary,
    clamp_monitor_limit, exam_window_of, is_offline_or_unsynced, schedule_to_show,
};
pub use domain::report_rules::{
    MAX_ABSENCE_NOTE_LENGTH, MAX_FIELD_NOTE_CATEGORY_LENGTH, MAX_FIELD_NOTE_LENGTH,
    MAX_INCIDENT_NOTES_LENGTH, assert_replaceable_status, assert_verifiable_status,
    report_locked_error, report_not_submitted_error, validate_absence_note, validate_field_note,
    validate_incident_notes,
};
pub use domain::reports::{
    ExamRoomFieldNote, ExamRoomFieldNoteWithSlot, ExamRoomReport, ExamRoomReportAbsence,
    ExamRoomReportAttachment, ExamRoomReportDraft, NewExamRoomFieldNote, NewExamRoomReportAbsence,
    RoomExecutionCondition, RoomReportStatus,
};
pub use domain::{
    AssignSeatInput, ExamEvent, ExamEventEdit, ExamEventStatus, ExamRoom, ExamRoomEdit,
    ExamRoomSeat, ExamRoomSupervisor, ExamSessionAuditLog, ExamSessionStatus, NewExamEvent,
    NewExamRoom, NewExamRoomSeat, NewExamSessionAuditLog, RecoverySession, SessionAuditAction,
    assert_extra_minutes, assert_recovery_reason, assert_total_extra_minutes,
    interleave_by_classroom, past_end_limit, room_scope,
};
pub use dtos::{
    AssignSeatsRequest, AssignSupervisorRequest, AttendanceFileDto, AttendanceListQuery,
    AttendanceUploadForm, AuditLogDto, CreateExamEventRequest, CreateExamRoomRequest, ExamEventDto,
    ExamEventQuery, ExamRoomDto, ExamRoomSeatInput, ExamRoomSeatResponseDto, ExtendRoomTimeRequest,
    GenerateRoomSlotsResponseDto, GenerateSeatRulesInput, GenerateSeatStudentInput,
    GenerateSeatsMode, GenerateSeatsRequest, GenerateSeatsResponseDto, GenerateSeatsRoomDto,
    IssueSemesterNumbersRequest, IssueSemesterNumbersResponseDto, LookupParticipantNumbersRequest,
    LookupParticipantNumbersResponseDto, NullablePatch, ParticipantNumberItemDto, PrintPackDto,
    PrintPackEventDto, PrintPackQuery, PrintPackRoomDto, PrintPackStudentDto,
    PrintPackSupervisorDto, PrintPackTechnicianDto, RecordRoomAbsenceRequest,
    RecordRoomFieldNoteRequest, RecoveryReasonRequest, RecoverySessionDto, ReportAbsenceDto,
    ReportAuditDto, ReportFieldNoteDto, ReportFileUploadForm, ReportScheduleDto,
    ResetCredentialsDto, ResetCredentialsItemDto, ResetCredentialsRequest, RoomAccessCodeDto,
    RoomFieldNoteDto, RoomMonitorAbsenceDto, RoomMonitorLastEventDto, RoomMonitorMetaDto,
    RoomMonitorParticipantDto, RoomMonitorQuery, RoomMonitorResponseDto, RoomMonitorRoomDto,
    RoomMonitorSessionDto, RoomMonitorSummaryDto, RoomMonitorTokenDto, RoomMonitorWindowDto,
    RoomOverviewDto, RoomOverviewQuery, RoomReportDto, RoomReportListQuery, RoomReportSlotDto,
    RoomReportSummaryDto, SeatFlagDto, SeatLayoutDto, SeatPlanSeatDto, SeatPlanStudentDto,
    SubstituteSupervisorRequest, SupervisorSlotDto, UpdateExamEventRequest, UpdateExamRoomRequest,
    UpdateRoomReportRequest,
};
pub use http::{
    ExamRoomsApi, bulk_router, events_router, participant_numbers_router, rooms_router,
    upload_10mb_router,
};
pub use seat_generate::{
    PlanRoom, PlanStudent, PlannedSeat, SeatGender, SeatOrder, SeatPlan, SeatRules,
    assert_can_replace_seats, generate_seat_plan, generate_seat_plan_with_layouts,
};
pub use seat_layout::{SeatLayout, SeatPosition, SeatSide, desk_of, layout_of, position_of};
pub use use_cases::{
    PERM_EVENTS_MANAGE, PERM_EVENTS_READ, PERM_MANAGE_ALL, PERM_READ_ALL, PERM_SUPERVISE,
    PERM_TECHNICIAN, RoomAccessService, find_room_by_id, find_seat,
    list_absences_by_schedule_student, list_absences_by_schedule_students, visible_rooms,
    write_session_audit_log,
};
