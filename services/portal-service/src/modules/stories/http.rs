mod admin;
mod lifecycle;
mod public;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(paths(
    admin::handle_list_stories,
    admin::handle_get_story,
    admin::handle_create_story,
    admin::handle_update_story,
    lifecycle::handle_publish_story,
    lifecycle::handle_unpublish_story,
    lifecycle::handle_archive_story,
    lifecycle::handle_delete_story,
    lifecycle::handle_restore_story,
    public::handle_list_public_stories,
))]
pub(crate) struct StoriesApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/stories",
            get(admin::handle_list_stories).post(admin::handle_create_story),
        )
        .route(
            "/portal/stories/{id}",
            get(admin::handle_get_story)
                .patch(admin::handle_update_story)
                .delete(lifecycle::handle_delete_story),
        )
        .route(
            "/portal/stories/{id}/publish",
            post(lifecycle::handle_publish_story),
        )
        .route(
            "/portal/stories/{id}/unpublish",
            post(lifecycle::handle_unpublish_story),
        )
        .route(
            "/portal/stories/{id}/archive",
            post(lifecycle::handle_archive_story),
        )
        .route(
            "/portal/stories/{id}/restore",
            post(lifecycle::handle_restore_story),
        )
        .route(
            "/portal/public/stories",
            get(public::handle_list_public_stories),
        )
}
