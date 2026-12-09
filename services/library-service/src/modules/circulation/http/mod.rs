pub(crate) mod fine_handlers;
pub(crate) mod loan_action_handlers;
pub(crate) mod loan_read_handlers;

use axum::Router;

use crate::state::LibraryState;

pub(crate) fn router() -> Router<LibraryState> {
    Router::new()
        .merge(loan_read_handlers::router())
        .merge(loan_action_handlers::router())
        .merge(fine_handlers::router())
}
