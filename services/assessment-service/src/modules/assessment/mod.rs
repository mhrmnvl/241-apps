mod domain;
mod domain_exam;
mod http;
mod models_items;
mod models_scores;
mod repo;
pub mod score_writer;
mod use_cases;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::AssessmentApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
