pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::StudentState;

pub use http::GraduationsApi;

pub fn router() -> Router<StudentState> {
    http::router()
}

pub fn bulk_router() -> Router<StudentState> {
    http::bulk_router()
}
