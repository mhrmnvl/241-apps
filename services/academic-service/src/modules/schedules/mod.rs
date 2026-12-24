mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use http::SchedulesApi;
pub(crate) use repo::place_repo::place_schedule_tx;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}

pub(crate) fn batch_router() -> Router<AcademicState> {
    http::batch_router()
}
