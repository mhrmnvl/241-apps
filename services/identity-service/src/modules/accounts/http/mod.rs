pub mod handlers;
pub mod lifecycle_handlers;

use axum::Router;
use axum::routing::{delete, get, patch, post};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/accounts", post(handlers::handle_provision))
        .route("/accounts/lookup", get(handlers::handle_lookup))
        .route("/accounts/lookups", post(handlers::handle_lookups))
        .route(
            "/accounts/{userId}",
            get(lifecycle_handlers::handle_get_one)
                .patch(lifecycle_handlers::handle_set_active)
                .delete(lifecycle_handlers::handle_deprovision),
        )
        .route(
            "/accounts/{userId}/take-back",
            delete(lifecycle_handlers::handle_take_back),
        )
        .route(
            "/accounts/{userId}/profile",
            patch(lifecycle_handlers::handle_update_profile),
        )
        .route(
            "/accounts/{userId}/roles",
            post(lifecycle_handlers::handle_assign_role),
        )
}

pub fn bulk_router() -> Router<IdentityState> {
    Router::new().route(
        "/accounts/passwords/reset",
        post(handlers::handle_reset_passwords),
    )
}
