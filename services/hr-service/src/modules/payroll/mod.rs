pub mod assignments;
pub mod audit;
pub(crate) mod components;
pub mod domain;
pub mod error;

use axum::Router;

use crate::state::HrState;

pub(crate) fn router() -> Router<HrState> {
    Router::new()
        .merge(components::router())
        .merge(assignments::router())
}
