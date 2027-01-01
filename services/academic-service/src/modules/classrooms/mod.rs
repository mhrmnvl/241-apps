mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::ClassroomsApi;
pub(crate) use repo::year_copy::copy_supervisor_tx;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}
