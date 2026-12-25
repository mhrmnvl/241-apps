pub(crate) mod dto;
pub(crate) mod http;
mod use_cases;

use axum::Router;

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
