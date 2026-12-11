mod navigation;
mod pages;
mod public;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use super::domain::{
    CreateNavItemInput, CreatePageInput, NavItemDto, PageVersionInput, PortalPageDto,
    PublicNavItemDto, PublicPageDto, ReorderNavItemsInput, UpdateNavItemInput, UpdatePageInput,
};
use crate::shared::visibility::ContentStatus;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(
        pages::handle_list_pages,
        pages::handle_get_page,
        pages::handle_create_page,
        pages::handle_update_page,
        pages::handle_publish_page,
        pages::handle_unpublish_page,
        pages::handle_delete_page,
        navigation::handle_list_nav_items,
        navigation::handle_create_nav_item,
        navigation::handle_reorder_nav_items,
        navigation::handle_update_nav_item,
        navigation::handle_delete_nav_item,
        public::handle_list_public_navigation,
        public::handle_get_public_page,
    ),
    components(schemas(
        PortalPageDto,
        PublicPageDto,
        NavItemDto,
        PublicNavItemDto,
        ContentStatus,
        CreatePageInput,
        UpdatePageInput,
        PageVersionInput,
        CreateNavItemInput,
        UpdateNavItemInput,
        ReorderNavItemsInput,
    ))
)]
pub(crate) struct PagesApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/pages",
            get(pages::handle_list_pages).post(pages::handle_create_page),
        )
        .route(
            "/portal/pages/{id}",
            get(pages::handle_get_page)
                .patch(pages::handle_update_page)
                .delete(pages::handle_delete_page),
        )
        .route(
            "/portal/pages/{id}/publish",
            post(pages::handle_publish_page),
        )
        .route(
            "/portal/pages/{id}/unpublish",
            post(pages::handle_unpublish_page),
        )
        .route(
            "/portal/navigation",
            get(navigation::handle_list_nav_items).post(navigation::handle_create_nav_item),
        )
        .route(
            "/portal/navigation/order",
            patch(navigation::handle_reorder_nav_items),
        )
        .route(
            "/portal/navigation/{id}",
            patch(navigation::handle_update_nav_item).delete(navigation::handle_delete_nav_item),
        )
        .route(
            "/portal/public/navigation",
            get(public::handle_list_public_navigation),
        )
        .route(
            "/portal/public/pages/{slug}",
            get(public::handle_get_public_page),
        )
}
