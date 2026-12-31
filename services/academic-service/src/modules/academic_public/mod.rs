mod domain;
mod dto;
mod http;
mod lists;
mod repo;
mod subject_groups;
mod timetable;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::AcademicPublicApi;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
