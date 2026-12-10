pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::StudentState;

pub use http::StudentParentsApi;

pub fn router() -> Router<StudentState> {
    http::router()
}
