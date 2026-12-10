pub(crate) mod handlers;

use axum::Router;
use axum::routing::{get, post};

use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-journals",
            get(handlers::handle_list_journals).post(handlers::handle_post_manual_journal),
        )
        .route(
            "/finance-journals/opening-balance",
            post(handlers::handle_post_opening_balance),
        )
        .route("/finance-journals/{id}", get(handlers::handle_get_journal))
        .route(
            "/finance-journals/{id}/reverse",
            post(handlers::handle_reverse_journal),
        )
}
