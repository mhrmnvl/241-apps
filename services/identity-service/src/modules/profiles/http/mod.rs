pub mod address_handlers;
pub mod batch_handlers;
pub mod internal_address_handlers;
pub mod profile_handlers;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, patch, post};
use platform_core::middleware::{DEFAULT_BODY_LIMIT_BYTES, body_limit_layer};

use crate::state::IdentityState;

const AVATAR_BODY_LIMIT: usize = 6 * 1024 * 1024;

pub fn router() -> Router<IdentityState> {
    let photo_route = Router::new()
        .route(
            "/profiles/me/photo",
            post(profile_handlers::set_my_photo).delete(profile_handlers::clear_my_photo),
        )
        .layer(DefaultBodyLimit::max(AVATAR_BODY_LIMIT))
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
        .route("/profiles/names", post(batch_handlers::profile_names))
        .route(
            "/profiles/by-role/{roleCode}",
            get(internal_address_handlers::list_by_role),
        )
        .route(
            "/profiles/{userId}",
            get(profile_handlers::get_by_user).patch(profile_handlers::update_by_user),
        )
        .route(
            "/profiles/{userId}/addresses",
            get(address_handlers::list_for_user).post(address_handlers::add_for_user),
        )
        .route(
            "/profiles/{userId}/addresses/{addressId}",
            patch(address_handlers::update_for_user).delete(address_handlers::remove_for_user),
        )
        .route(
            "/addresses",
            post(internal_address_handlers::record_address),
        )
        .route(
            "/addresses/by-user-ids",
            post(internal_address_handlers::batch_addresses),
        )
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .merge(photo_route)
}
