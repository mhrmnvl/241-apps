mod domain;
mod groups;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::ExamScoresApi;
pub(crate) use repo::find_stored_exam_period;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}
