pub(crate) mod http;

use axum::Router;

use crate::state::LibraryState;

pub(crate) fn router() -> Router<LibraryState> {
    http::router()
}
