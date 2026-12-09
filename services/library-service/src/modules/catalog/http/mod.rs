pub(crate) mod category_handlers;
pub(crate) mod copy_handlers;
pub(crate) mod title_handlers;

use axum::Router;

use crate::state::LibraryState;

pub(crate) fn router() -> Router<LibraryState> {
    Router::new()
        .merge(category_handlers::router())
        .merge(title_handlers::router())
        .merge(copy_handlers::router())
}
