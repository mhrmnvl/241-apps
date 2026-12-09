pub mod address_handlers;
pub mod batch_handlers;
pub mod profile_handlers;

use axum::Router;
use axum::routing::{get, patch, post};
use platform_core::middleware::body_limit_layer;

use crate::state::IdentityState;

const AVATAR_BODY_LIMIT: usize = 6 * 1024 * 1024;

pub fn router() -> Router<IdentityState> {
    let photo_route = Router::new()
        .route(
            "/profiles/me/photo",
            post(profile_handlers::set_my_photo).delete(profile_handlers::clear_my_photo),
        )
        .layer(body_limit_layer(AVATAR_BODY_LIMIT));

    Router::new()
        .route(
            "/profiles/me",
            get(profile_handlers::get_mine).patch(profile_handlers::update_mine),
        )
        .route(
            "/profiles/me/addresses",
            get(address_handlers::list_mine).post(address_handlers::add_mine),
        )
        .route(
            "/profiles/me/addresses/{addressId}",
            patch(address_handlers::update_mine).delete(address_handlers::remove_mine),
        )
        .route("/profiles/batch", post(batch_handlers::batch_profiles))
        .merge(photo_route)
}
