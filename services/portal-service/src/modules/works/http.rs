mod admin;
mod lifecycle;
mod public;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(paths(
    admin::handle_list_works,
    admin::handle_get_work,
    admin::handle_create_work,
    admin::handle_update_work,
    lifecycle::handle_publish_work,
    lifecycle::handle_unpublish_work,
    lifecycle::handle_archive_work,
    lifecycle::handle_delete_work,
    lifecycle::handle_restore_work,
    public::handle_list_public_works,
))]
pub(crate) struct WorksApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/works",
            get(admin::handle_list_works).post(admin::handle_create_work),
        )
        .route(
            "/portal/works/{id}",
            get(admin::handle_get_work)
                .patch(admin::handle_update_work)
                .delete(lifecycle::handle_delete_work),
        )
        .route(
            "/portal/works/{id}/publish",
            post(lifecycle::handle_publish_work),
        )
        .route(
            "/portal/works/{id}/unpublish",
            post(lifecycle::handle_unpublish_work),
        )
        .route(
            "/portal/works/{id}/archive",
            post(lifecycle::handle_archive_work),
        )
        .route(
            "/portal/works/{id}/restore",
            post(lifecycle::handle_restore_work),
        )
        .route(
            "/portal/public/works",
            get(public::handle_list_public_works),
        )
}
