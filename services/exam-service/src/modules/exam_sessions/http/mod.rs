mod admin_read;
mod admin_sessions;
mod client_headers;
mod session_answers;
mod session_paper;
mod session_telemetry;
mod student_exams;

use axum::Router;
use axum::middleware::from_fn;
use axum::routing::{get, post};
use service_kit::change_log::skip_change_log;
use utoipa::OpenApi;

use crate::modules::exam_activities::{ActivityStatus, ExamDeliveryMode, ExamOfflineKind};
use crate::modules::exam_schedules::ExamLifecycle;
use crate::modules::exam_sessions::domain::{
    CallSuspensionReason, ExamClient, ExamSessionStatus, MyExamStatus, SessionAuditAction,
    SessionEventType, TimelineKind,
};
use crate::modules::exam_sessions::dto::{
    AuditLogDto, ConfirmedAnswerDto, ExtendSessionTimeRequest, MyExamDto, PaperChoiceDto,
    PaperQuestionDto, RecordSessionEventsRequest, RecordSessionEventsResponseDto,
    RecordViolationsRequest, RecoveryReasonRequest, RecoverySessionDto, ResumeSessionRequest,
    ResumeSessionResponseDto, SaveAnswerItemRequest, SaveAnswerRequest, SaveAnswersBatchRequest,
    SaveAnswersBatchResponseDto, SavedAnswerAckDto, SavedAnswerDto, ScheduleSessionDto,
    SessionEventDto, SessionEventItemRequest, SessionHeartbeatDto, SessionPaperDto,
    SessionSuspensionDto, SessionSuspensionRequest, SessionTimelineEntryDto, SkippedAnswerItemDto,
    StartSessionRequest, StartedSessionDto, SubmitSessionRequest, SubmitSessionResponseDto,
    ViolationCountDto,
};
use crate::modules::questions::{AnswerPayload, ChoiceKey, QuestionType};
use crate::modules::seb::SebProof;
use crate::shared::policy::{ExamCategory, ExamPolicy, ExamType};
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        student_exams::handle_list_my_exams,
        student_exams::handle_start_session,
        session_paper::handle_get_questions,
        session_paper::handle_list_answers,
        session_paper::handle_get_session_file,
        session_answers::handle_save_answer,
        session_answers::handle_save_answers_batch,
        session_answers::handle_submit_session,
        session_telemetry::handle_record_violations,
        session_telemetry::handle_record_events,
        session_telemetry::handle_heartbeat,
        session_telemetry::handle_suspension,
        session_telemetry::handle_resume,
        admin_read::handle_list_schedule_sessions,
        admin_read::handle_list_session_audit_logs,
        admin_read::handle_get_session_timeline,
        admin_sessions::handle_release_session,
        admin_sessions::handle_reopen_session,
        admin_sessions::handle_reset_session,
        admin_sessions::handle_extend_session_time
    ),
    components(schemas(
        ExamType,
        ExamCategory,
        ExamPolicy,
        ExamDeliveryMode,
        ExamOfflineKind,
        ActivityStatus,
        ExamLifecycle,
        ExamClient,
        ExamSessionStatus,
        MyExamStatus,
        SessionEventType,
        SessionAuditAction,
        CallSuspensionReason,
        TimelineKind,
        ChoiceKey,
        QuestionType,
        AnswerPayload,
        SebProof,
        MyExamDto,
        StartSessionRequest,
        StartedSessionDto,
        PaperChoiceDto,
        PaperQuestionDto,
        SessionPaperDto,
        SavedAnswerDto,
        SaveAnswerRequest,
        SavedAnswerAckDto,
        SaveAnswerItemRequest,
        SaveAnswersBatchRequest,
        ConfirmedAnswerDto,
        SkippedAnswerItemDto,
        SaveAnswersBatchResponseDto,
        SubmitSessionRequest,
        SubmitSessionResponseDto,
        RecordViolationsRequest,
        ViolationCountDto,
        SessionEventItemRequest,
        RecordSessionEventsRequest,
        SessionEventDto,
        RecordSessionEventsResponseDto,
        SessionHeartbeatDto,
        SessionSuspensionRequest,
        SessionSuspensionDto,
        ResumeSessionRequest,
        ResumeSessionResponseDto,
        ScheduleSessionDto,
        RecoveryReasonRequest,
        ExtendSessionTimeRequest,
        RecoverySessionDto,
        AuditLogDto,
        SessionTimelineEntryDto
    ))
)]
pub struct ExamSessionsApi;

fn student_router() -> Router<ExamState> {
    Router::new()
        .route("/me/exams", get(student_exams::handle_list_my_exams))
        .route(
            "/me/exams/{scheduleId}/sessions",
            post(student_exams::handle_start_session),
        )
        .route(
            "/student-exams/{sessionId}/questions",
            get(session_paper::handle_get_questions),
        )
        .route(
            "/student-exams/{sessionId}/answers",
            get(session_paper::handle_list_answers).post(session_answers::handle_save_answer),
        )
        .route(
            "/student-exams/{sessionId}/files/{fileId}",
            get(session_paper::handle_get_session_file),
        )
        .route(
            "/student-exams/{sessionId}/violations",
            post(session_telemetry::handle_record_violations),
        )
        .route(
            "/student-exams/{sessionId}/events",
            post(session_telemetry::handle_record_events),
        )
        .route(
            "/student-exams/{sessionId}/heartbeat",
            post(session_telemetry::handle_heartbeat),
        )
        .route(
            "/student-exams/{sessionId}/suspension",
            post(session_telemetry::handle_suspension),
        )
        .route(
            "/student-exams/{sessionId}/resume",
            post(session_telemetry::handle_resume),
        )
        .layer(from_fn(skip_change_log))
}

fn admin_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-schedules/{id}/sessions",
            get(admin_read::handle_list_schedule_sessions),
        )
        .route(
            "/exam-sessions/{id}/audit-logs",
            get(admin_read::handle_list_session_audit_logs),
        )
        .route(
            "/exam-sessions/{id}/timeline",
            get(admin_read::handle_get_session_timeline),
        )
        .route(
            "/exam-sessions/{id}/release",
            post(admin_sessions::handle_release_session),
        )
        .route(
            "/exam-sessions/{id}/reopen",
            post(admin_sessions::handle_reopen_session),
        )
        .route(
            "/exam-sessions/{id}/reset",
            post(admin_sessions::handle_reset_session),
        )
        .route(
            "/exam-sessions/{id}/extend-time",
            post(admin_sessions::handle_extend_session_time),
        )
}

pub fn router() -> Router<ExamState> {
    student_router().merge(admin_router())
}

pub fn bulk_router() -> Router<ExamState> {
    Router::new()
        .route(
            "/student-exams/{sessionId}/answers/batch",
            post(session_answers::handle_save_answers_batch),
        )
        .route(
            "/student-exams/{sessionId}/submit",
            post(session_answers::handle_submit_session),
        )
        .layer(from_fn(skip_change_log))
}
