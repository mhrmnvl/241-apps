pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::EmployeeState;

pub(crate) fn router() -> Router<EmployeeState> {
    http::router()
}
