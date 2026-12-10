mod domain;
mod dtos;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::CalendarsApi;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
