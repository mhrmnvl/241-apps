pub(crate) mod categories;
pub(crate) mod funds;

use axum::Router;

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .merge(funds::router())
        .merge(categories::router())
}
