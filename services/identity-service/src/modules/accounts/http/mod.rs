pub mod handlers;
pub mod lifecycle_handlers;

use axum::Router;
use axum::routing::{get, patch, post};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/accounts", post(handlers::provision))
        .route("/accounts/lookup", get(handlers::lookup))
        .route("/accounts/lookups", post(handlers::lookups))
        .route(
            "/accounts/{userId}",
            get(lifecycle_handlers::get_one)
                .patch(lifecycle_handlers::set_active)
                .delete(lifecycle_handlers::deprovision),
        )
        .route(
            "/accounts/{userId}/profile",
            patch(lifecycle_handlers::update_profile),
        )
        .route(
            "/accounts/{userId}/roles",
            post(lifecycle_handlers::assign_role),
        )
}

pub fn bulk_router() -> Router<IdentityState> {
    Router::new().route("/accounts/passwords/reset", post(handlers::reset_passwords))
}
