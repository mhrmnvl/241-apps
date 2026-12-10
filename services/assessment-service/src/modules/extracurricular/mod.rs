mod domain;
mod http;
mod repo;
mod repo_homeroom;
mod use_cases;

use axum::Router;

use crate::state::AssessmentState;

pub(crate) use http::ExtracurricularApi;

pub(crate) fn router() -> Router<AssessmentState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    http::bulk_router()
}
