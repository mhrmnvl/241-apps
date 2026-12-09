mod domain;
mod dtos;
mod http;
mod repo;
mod subject_groups;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::AcademicPublicApi;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
