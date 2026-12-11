mod handlers;

use axum::Router;
use axum::routing::{get, patch};
use utoipa::OpenApi;

use crate::modules::exam_grading::domain::ScorePublicationStatus;
use crate::modules::exam_grading::dtos::{
    GradeAnswerRequest, GradingChoiceDto, GradingItemDto, GradingScheduleDto,
    GradingSessionDetailDto, GradingSessionRowDto, GradingSessionSummaryDto,
};
use crate::modules::exam_schedules::ExamScheduleKind;
use crate::modules::exam_sessions::ExamSessionStatus;
use crate::modules::questions::{AnswerPayload, ChoiceKey, QuestionType};
use crate::shared::policy::{ExamCategory, ExamType};
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_schedules,
        handlers::handle_list_sessions,
        handlers::handle_list_schedule_details,
        handlers::handle_get_session,
        handlers::handle_grade_answer
    ),
    components(schemas(
        ExamType,
        ExamCategory,
        ExamScheduleKind,
        ExamSessionStatus,
        ScorePublicationStatus,
        ChoiceKey,
        QuestionType,
        AnswerPayload,
        GradeAnswerRequest,
        GradingScheduleDto,
        GradingSessionRowDto,
        GradingChoiceDto,
        GradingItemDto,
        GradingSessionSummaryDto,
        GradingSessionDetailDto
    ))
)]
pub struct ExamGradingApi;

pub fn router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-grading/schedules",
            get(handlers::handle_list_schedules),
        )
        .route(
            "/exam-grading/schedules/{scheduleId}/sessions",
            get(handlers::handle_list_sessions),
        )
        .route(
            "/exam-grading/sessions/{sessionId}",
            get(handlers::handle_get_session),
        )
        .route(
            "/exam-grading/sessions/{sessionId}/answers/{questionId}",
            patch(handlers::handle_grade_answer),
        )
}

pub fn bulk_router() -> Router<ExamState> {
    Router::new().route(
        "/exam-grading/schedules/{scheduleId}/sessions/details",
        get(handlers::handle_list_schedule_details),
    )
}
