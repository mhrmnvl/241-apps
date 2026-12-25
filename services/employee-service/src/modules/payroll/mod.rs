pub mod assignments;
pub mod audit;
pub(crate) mod components;
pub mod domain;
pub mod error;
pub mod payslips;
pub mod runs;

use axum::Router;

use crate::state::EmployeeState;

pub(crate) fn router() -> Router<EmployeeState> {
    Router::new()
        .merge(components::router())
        .merge(assignments::router())
        .merge(runs::router())
        .merge(payslips::router())
}
