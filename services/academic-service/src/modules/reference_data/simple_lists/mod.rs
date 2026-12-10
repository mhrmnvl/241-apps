pub(crate) mod domain;
mod http;
pub(crate) mod kind;
pub(crate) mod openapi;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
