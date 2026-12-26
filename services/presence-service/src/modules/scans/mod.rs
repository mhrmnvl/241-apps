pub(crate) mod domain;
pub(crate) mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::PresenceState;

pub(crate) fn router() -> Router<PresenceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<PresenceState> {
    http::bulk_router()
}
