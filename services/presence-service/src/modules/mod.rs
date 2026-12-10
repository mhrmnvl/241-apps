pub mod credentials;
pub mod devices;

use axum::Router;

use crate::state::PresenceState;

pub fn router() -> Router<PresenceState> {
    Router::new()
        .merge(devices::router())
        .merge(credentials::router())
}

pub fn bulk_router() -> Router<PresenceState> {
    Router::new().merge(credentials::bulk_router())
}
