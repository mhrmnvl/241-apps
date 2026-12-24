pub(crate) mod domain;
pub(crate) mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<FinanceState> {
    http::upload_router()
}
