pub(crate) mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use dto::{
    CreatePayrollRunInput, PayrollActorDto, PayrollRunDto, PayrollRunQuery, PayrollRunTotalsDto,
    RecalculatedPayrollRunDto,
};

use crate::state::EmployeeState;

pub(super) fn router() -> Router<EmployeeState> {
    http::router()
}
