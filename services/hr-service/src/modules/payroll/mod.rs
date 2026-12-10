pub mod assignments;
pub mod audit;
pub(crate) mod components;
pub mod domain;
pub mod error;
pub mod payslips;
pub mod runs;

use axum::Router;

use crate::state::HrState;

pub(crate) fn router() -> Router<HrState> {
    Router::new()
        .merge(components::router())
        .merge(assignments::router())
        .merge(runs::router())
        .merge(payslips::router())
}
