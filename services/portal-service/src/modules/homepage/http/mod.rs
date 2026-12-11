mod admin;
mod crawler;
mod public;
mod static_assets;

use axum::Extension;
use axum::Router;
use axum::routing::get;
use utoipa::OpenApi;

use super::domain::{
    HomepageItemDto, HomepageResponseDto, HomepageSectionDto, HomepageSectionKind,
    HomepageSectionSettingDto, PageMetaDto, PageMetaType, PublicSearchResponseDto, SitemapEntryDto,
    UpdateHomepageSectionInput,
};
use crate::modules::agenda::AgendaSummaryDto;
use crate::modules::gallery::AlbumSummaryDto;
use crate::modules::pages::PublicSearchPageItemDto;
use crate::modules::posts::PostSummaryDto;
use crate::modules::taxonomy::{PostCategoryRefDto, PostTagRefDto};
use crate::shared::visibility::PostType;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(
        admin::handle_list_sections,
        admin::handle_update_section,
        public::handle_get_public_homepage,
        public::handle_public_search,
        public::handle_public_meta,
        public::handle_public_sitemap,
    ),
    components(schemas(
        HomepageSectionSettingDto,
        UpdateHomepageSectionInput,
        HomepageSectionKind,
        HomepageItemDto,
        HomepageSectionDto,
        HomepageResponseDto,
        PublicSearchResponseDto,
        PageMetaType,
        PageMetaDto,
        SitemapEntryDto,
        PostSummaryDto,
        AgendaSummaryDto,
        AlbumSummaryDto,
        PublicSearchPageItemDto,
        PostCategoryRefDto,
        PostTagRefDto,
        PostType,
    ))
)]
pub(crate) struct HomepageApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/homepage/sections",
            get(admin::handle_list_sections),
        )
        .route(
            "/portal/homepage/sections/{key}",
            axum::routing::patch(admin::handle_update_section),
        )
        .route(
            "/portal/public/homepage",
            get(public::handle_get_public_homepage),
        )
        .route("/portal/public/search", get(public::handle_public_search))
        .route("/portal/public/meta", get(public::handle_public_meta))
        .route("/portal/public/sitemap", get(public::handle_public_sitemap))
}

pub(crate) fn crawler_router() -> Router<PortalState> {
    Router::new()
        .route("/sitemap.xml", get(crawler::handle_sitemap_xml))
        .route("/robots.txt", get(crawler::handle_robots_txt))
        .route("/", get(crawler::handle_spa_root))
        .fallback(crawler::handle_spa_fallback)
        .layer(Extension(static_assets::HtmlCache::default()))
}
