pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::HrState;

pub(crate) fn router() -> Router<HrState> {
    http::router()
}
