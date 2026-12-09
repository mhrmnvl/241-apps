mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::TeachingAssignmentsApi;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
