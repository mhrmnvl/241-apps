pub mod internal_handlers;
pub mod named_handlers;

pub use internal_handlers::{get_provinces, get_region_children};
pub use named_handlers::{get_blood_types, get_religions};

use axum::Router;
use axum::routing::{get, post};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route(
            "/religions",
            get(named_handlers::get_religions).post(named_handlers::create_religion),
        )
        .route(
            "/religions/active",
            get(internal_handlers::get_active_religions),
        )
        .route(
            "/religions/by-ids",
            post(internal_handlers::batch_religions_by_ids),
        )
        .route(
            "/religions/{id}",
            get(named_handlers::get_religion)
                .patch(named_handlers::update_religion)
                .delete(named_handlers::delete_religion),
        )
        .route(
            "/blood-types",
            get(named_handlers::get_blood_types).post(named_handlers::create_blood_type),
        )
        .route(
            "/blood-types/by-ids",
            post(internal_handlers::batch_blood_types_by_ids),
        )
        .route(
            "/blood-types/{id}",
            get(named_handlers::get_blood_type)
                .patch(named_handlers::update_blood_type)
                .delete(named_handlers::delete_blood_type),
        )
        .route("/regions/provinces", get(internal_handlers::get_provinces))
        .route(
            "/regions/by-codes",
            post(internal_handlers::batch_regions_by_codes),
        )
        .route(
            "/regions/{code}/children",
            get(internal_handlers::get_region_children),
        )
}
