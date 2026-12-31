mod domain;
mod http;
mod order;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::SubjectGroupsApi;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
