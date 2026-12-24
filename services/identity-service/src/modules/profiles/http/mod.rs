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

fn photo_router() -> Router<IdentityState> {
    Router::new()
        .route(
            "/profiles/me/photo",
            post(profile_handlers::handle_set_my_photo)
                .delete(profile_handlers::handle_clear_my_photo),
        )
        .layer(DefaultBodyLimit::max(AVATAR_BODY_LIMIT))
        .layer(body_limit_layer(AVATAR_BODY_LIMIT))
}

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route(
            "/profiles/me",
            get(profile_handlers::handle_get_mine).patch(profile_handlers::handle_update_mine),
        )
        .route(
            "/profiles/me/addresses",
            get(address_handlers::handle_list_mine).post(address_handlers::handle_add_mine),
        )
        .route(
            "/profiles/me/addresses/{addressId}",
            patch(address_handlers::handle_update_mine)
                .delete(address_handlers::handle_remove_mine),
        )
        .route(
            "/profiles/by-ids",
            post(batch_handlers::handle_batch_profiles),
        )
        .route(
            "/profiles/names",
            post(batch_handlers::handle_profile_names),
        )
        .route(
            "/profiles/{userId}",
            get(profile_handlers::handle_get_by_user)
                .patch(profile_handlers::handle_update_by_user),
        )
        .route(
            "/profiles/{userId}/addresses",
            get(address_handlers::handle_list_for_user).post(address_handlers::handle_add_for_user),
        )
        .route(
            "/profiles/{userId}/addresses/{addressId}",
            patch(address_handlers::handle_update_for_user)
                .delete(address_handlers::handle_remove_for_user),
        )
        .route(
            "/addresses",
            post(internal_address_handlers::handle_record_address),
        )
        .route(
            "/addresses/by-user-ids",
            post(internal_address_handlers::handle_batch_addresses),
        )
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES))
        .merge(photo_router())
}
