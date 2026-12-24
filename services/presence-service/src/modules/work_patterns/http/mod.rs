pub(crate) mod assignments_holidays;
pub(crate) mod dto;
pub(crate) mod patterns;

use axum::Router;

use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .merge(patterns::router())
        .merge(assignments_holidays::router())
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    assignments_holidays::bulk_router()
}
