pub mod address_social_handlers;
pub mod type_handlers;
pub mod unit_handlers;

pub use unit_handlers::handle_get_profile;

use axum::Router;
use axum::routing::{get, patch};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route(
            "/school-units/profile",
            get(unit_handlers::handle_get_profile),
        )
        .route(
            "/school-units/letterhead",
            get(unit_handlers::handle_get_letterhead),
        )
        .route(
            "/school-units",
            get(unit_handlers::handle_get_unit)
                .post(unit_handlers::handle_create_unit)
                .patch(unit_handlers::handle_update_unit),
        )
        .route(
            "/school-unit-addresses",
            get(address_social_handlers::handle_get_address)
                .post(address_social_handlers::handle_create_address)
                .patch(address_social_handlers::handle_update_address)
                .delete(address_social_handlers::handle_delete_address),
        )
        .route(
            "/school-unit-social-medias",
            get(address_social_handlers::handle_list_socials)
                .post(address_social_handlers::handle_create_social),
        )
        .route(
            "/school-unit-social-medias/{id}",
            patch(address_social_handlers::handle_update_social)
                .delete(address_social_handlers::handle_delete_social),
        )
        .route(
            "/school-unit-types",
            get(type_handlers::handle_list_types).post(type_handlers::handle_create_type),
        )
        .route(
            "/school-unit-types/{id}",
            get(type_handlers::handle_get_type)
                .patch(type_handlers::handle_update_type)
                .delete(type_handlers::handle_delete_type),
        )
}
