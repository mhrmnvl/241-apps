mod admin_handlers;
mod lifecycle_handlers;
mod public_handlers;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use super::domain::{
    AnnouncementScope, CreatePostInput, PinPostInput, PostAdminDetailDto, PostAdminSummaryDto,
    PostDetailDto, PostSummaryDto, PublishPostInput, UpdatePostInput, VersionInput,
};
use crate::modules::taxonomy::{PostCategoryRefDto, PostTagRefDto};
use crate::shared::error::UnprocessableEnvelope;
use crate::shared::visibility::{ContentStatus, PostType};
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(
        admin_handlers::handle_list_posts,
        admin_handlers::handle_get_post,
        admin_handlers::handle_preview_post,
        admin_handlers::handle_create_post,
        admin_handlers::handle_update_post,
        lifecycle_handlers::handle_publish_post,
        lifecycle_handlers::handle_unpublish_post,
        lifecycle_handlers::handle_archive_post,
        lifecycle_handlers::handle_pin_post,
        lifecycle_handlers::handle_delete_post,
        lifecycle_handlers::handle_restore_post,
        public_handlers::handle_list_public_posts,
        public_handlers::handle_get_public_post,
        public_handlers::handle_get_related_posts,
    ),
    components(schemas(
        PostSummaryDto,
        PostDetailDto,
        PostAdminSummaryDto,
        PostAdminDetailDto,
        PostCategoryRefDto,
        PostTagRefDto,
        PostType,
        ContentStatus,
        AnnouncementScope,
        CreatePostInput,
        UpdatePostInput,
        VersionInput,
        PublishPostInput,
        PinPostInput,
        UnprocessableEnvelope,
    ))
)]
pub(crate) struct PostsApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/posts",
            get(admin_handlers::handle_list_posts).post(admin_handlers::handle_create_post),
        )
        .route(
            "/portal/posts/{id}",
            get(admin_handlers::handle_get_post)
                .patch(admin_handlers::handle_update_post)
                .delete(lifecycle_handlers::handle_delete_post),
        )
        .route(
            "/portal/posts/{id}/preview",
            get(admin_handlers::handle_preview_post),
        )
        .route(
            "/portal/posts/{id}/publish",
            post(lifecycle_handlers::handle_publish_post),
        )
        .route(
            "/portal/posts/{id}/unpublish",
            post(lifecycle_handlers::handle_unpublish_post),
        )
        .route(
            "/portal/posts/{id}/archive",
            post(lifecycle_handlers::handle_archive_post),
        )
        .route(
            "/portal/posts/{id}/pin",
            post(lifecycle_handlers::handle_pin_post),
        )
        .route(
            "/portal/posts/{id}/restore",
            post(lifecycle_handlers::handle_restore_post),
        )
        .route(
            "/portal/public/posts",
            get(public_handlers::handle_list_public_posts),
        )
        .route(
            "/portal/public/posts/{type}/{slug}",
            get(public_handlers::handle_get_public_post),
        )
        .route(
            "/portal/public/posts/{type}/{slug}/related",
            get(public_handlers::handle_get_related_posts),
        )
}
