pub(crate) mod dto;
pub(crate) mod http;

use axum::Router;

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
