pub(crate) mod http;
mod repo;

use axum::Router;

use crate::state::LibraryState;

pub(crate) fn router() -> Router<LibraryState> {
    http::router()
}
