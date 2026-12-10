pub(crate) mod accounting;
pub(crate) mod billing_savings;
pub(crate) mod cash;
pub(crate) mod export;

use axum::Router;

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .merge(cash::router())
        .merge(accounting::router())
        .merge(billing_savings::router())
}

pub(super) fn bulk_router() -> Router<FinanceState> {
    export::bulk_router()
}
