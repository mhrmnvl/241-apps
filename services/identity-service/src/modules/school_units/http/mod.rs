pub mod address_social_handlers;
pub mod type_handlers;
pub mod unit_handlers;

pub use unit_handlers::get_profile;

use axum::Router;
use axum::routing::{get, patch};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/school-units/profile", get(unit_handlers::get_profile))
        .route(
            "/school-units/letterhead",
            get(unit_handlers::get_letterhead),
        )
        .route(
            "/school-units",
            get(unit_handlers::get_unit)
                .post(unit_handlers::create_unit)
                .patch(unit_handlers::update_unit),
        )
        .route(
            "/school-unit-addresses",
            get(address_social_handlers::get_address)
                .post(address_social_handlers::create_address)
                .patch(address_social_handlers::update_address)
                .delete(address_social_handlers::delete_address),
        )
        .route(
            "/school-unit-social-medias",
            get(address_social_handlers::list_socials).post(address_social_handlers::create_social),
        )
        .route(
            "/school-unit-social-medias/{id}",
            patch(address_social_handlers::update_social)
                .delete(address_social_handlers::delete_social),
        )
        .route(
            "/school-unit-types",
            get(type_handlers::list_types).post(type_handlers::create_type),
        )
        .route(
            "/school-unit-types/{id}",
            get(type_handlers::get_type)
                .patch(type_handlers::update_type)
                .delete(type_handlers::delete_type),
        )
}
