pub mod domain;
pub mod dtos;
mod http;
mod repo;
mod use_cases;

pub use domain::{
    GradingChoice, GradingItem, GradingSchedule, GradingSessionDetail, GradingSessionRow,
    GradingSessionSummary, HasSessionSchedule, MAX_GRADE_NOTE_LEN, MAX_PERMANENT_FAILURES,
    MAX_PUBLISH_ROUNDS, PAPER_NOTE, PUBLISH_BATCH, ScheduleSessionCounts, ScorePublicationStatus,
    by_position, format_schedule_title, is_blank_answer, is_manual_question, publication_wait_ms,
    to_grading_item, to_grading_session_detail, validate_grade_input, without_superseded_sessions,
};
pub use dtos::{
    GradeAnswerRequest, GradingChoiceDto, GradingItemDto, GradingScheduleDto, GradingScheduleQuery,
    GradingSessionDetailDto, GradingSessionQuery, GradingSessionRowDto, GradingSessionSummaryDto,
};
pub use http::{ExamGradingApi, bulk_router, router};
pub use use_cases::publish_scores::publish_pending_scores;

#[cfg(test)]
pub(crate) mod test_support {
    pub(crate) use super::repo::publications::mark_sent;
}
