pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use http::dto::{
    CreatePayrollRunInput, PayrollActorDto, PayrollRunDto, PayrollRunQuery, PayrollRunTotalsDto,
    RecalculatedPayrollRunDto,
};

use crate::state::HrState;

pub(super) fn router() -> Router<HrState> {
    http::router()
}
