pub(crate) mod read_handlers;
pub(crate) mod write_handlers;

use axum::Router;
use axum::routing::{get, post};

use crate::modules::templates::http::read_handlers::{handle_get_template, handle_list_templates};
use crate::modules::templates::http::write_handlers::{
    handle_create_template, handle_delete_template, handle_duplicate_template,
    handle_update_template,
};
use crate::state::CorrespondenceState;

pub(crate) fn router() -> Router<CorrespondenceState> {
    Router::new()
        .route(
            "/correspondence/templates",
            get(handle_list_templates).post(handle_create_template),
        )
        .route(
            "/correspondence/templates/{id}",
            get(handle_get_template)
                .patch(handle_update_template)
                .delete(handle_delete_template),
        )
        .route(
            "/correspondence/templates/{id}/duplicate",
            post(handle_duplicate_template),
        )
}
