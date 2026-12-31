mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::SubjectsApi;
pub(crate) use repo::commands::save_subject_places_tx;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
