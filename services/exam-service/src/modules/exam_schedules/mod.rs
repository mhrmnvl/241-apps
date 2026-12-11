pub mod domain;
pub mod dtos;
mod http;
mod repo;
mod use_cases;

pub use domain::{
    AbsenteeRow, AccessCodeResult, Eligibility, ExamLifecycle, ExamSchedule, ExamScheduleKind,
    ExamScheduleStatus, ExamScheduleView, MAX_DURATION_MINUTES, MAX_WINDOW_DAYS, MakeupReason,
    MakeupRefusal, NewParticipant, OpenableSchedule, ParticipantRow, ParticipantStatus,
    ScheduleParticipant, ScheduleWindow, Sitting, SittingOutcome, SittingStatus, assert_openable,
    assert_post_session_patch_allowed, assert_uses_token, assert_window_not_past,
    assess_makeup_eligibility, code_scope_of_schedule, exam_lifecycle, lifecycle_window,
    refusal_message, schedule_lifecycle, sitting_outcome, validate_min_submit_minutes,
    validate_schedule_window,
};
pub use dtos::{
    AbsenteeDto, AccessCodeDto, AddParticipantsRequest, CreateExamScheduleRequest,
    CreateMakeupRequest, EventPatch, ExamScheduleDto, ExamScheduleQuery, MakeupParticipantRequest,
    ParticipantDto, UpdateExamScheduleRequest,
};
pub use http::{ExamSchedulesApi, router};
pub use use_cases::{
    ExamScheduleGradingQuery, PaginatedSchedules, find_makeups_for_student, find_makeups_of,
    find_participation, find_schedule_by_id, find_schedules_by_ids, find_schedules_for_classroom,
    find_schedules_for_grading, list_offline_by_semester, list_schedule_ids_by_package,
    list_schedule_participants, list_schedules_for_event_window,
};
