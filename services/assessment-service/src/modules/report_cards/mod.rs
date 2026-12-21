mod domain;
mod dtos;
mod dtos_enrollment;
mod http;
mod repo;
pub(crate) mod use_cases;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::ReportCardsApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
