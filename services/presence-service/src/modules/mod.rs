use axum::Router;

use crate::state::PresenceState;

pub fn router() -> Router<PresenceState> {
    Router::new()
}

pub fn bulk_router() -> Router<PresenceState> {
    Router::new()
}
