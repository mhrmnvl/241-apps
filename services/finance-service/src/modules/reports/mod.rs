pub(crate) mod domain;
pub(crate) mod dto;
mod excel;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<FinanceState> {
    http::bulk_router()
}
