pub(crate) mod plans;
pub(crate) mod realization;

use axum::Router;

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .merge(plans::router())
        .merge(realization::router())
}

pub(super) fn bulk_router() -> Router<FinanceState> {
    realization::bulk_router()
}
