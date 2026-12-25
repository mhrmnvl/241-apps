pub mod internal_handlers;
pub mod named_handlers;

use axum::Router;
use axum::routing::{get, post};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route(
            "/religions",
            get(named_handlers::handle_get_religions).post(named_handlers::handle_create_religion),
        )
        .route(
            "/religions/active",
            get(internal_handlers::handle_get_active_religions),
        )
        .route(
            "/religions/by-ids",
            post(internal_handlers::handle_batch_religions_by_ids),
        )
        .route(
            "/religions/{id}",
            get(named_handlers::handle_get_religion)
                .patch(named_handlers::handle_update_religion)
                .delete(named_handlers::handle_delete_religion),
        )
        .route(
            "/blood-types",
            get(named_handlers::handle_get_blood_types)
                .post(named_handlers::handle_create_blood_type),
        )
        .route(
            "/blood-types/by-ids",
            post(internal_handlers::handle_batch_blood_types_by_ids),
        )
        .route(
            "/blood-types/{id}",
            get(named_handlers::handle_get_blood_type)
                .patch(named_handlers::handle_update_blood_type)
                .delete(named_handlers::handle_delete_blood_type),
        )
        .route(
            "/regions/provinces",
            get(internal_handlers::handle_get_provinces),
        )
        .route(
            "/regions/by-codes",
            post(internal_handlers::handle_batch_regions_by_codes),
        )
        .route(
            "/regions/{code}/children",
            get(internal_handlers::handle_get_region_children),
        )
}
