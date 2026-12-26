mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::ReportCardFormatApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
