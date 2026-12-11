mod domain;
mod html_builder;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::PortalState;

pub use domain::{
    HomepageItemDto, HomepageResponseDto, HomepageSectionDto, HomepageSectionKind,
    HomepageSectionSettingDto, PageMetaDto, PageMetaType, PublicSearchResponseDto, SitemapEntryDto,
    UpdateHomepageSectionInput,
};
pub(crate) use http::HomepageApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

pub(crate) fn crawler_router() -> Router<PortalState> {
    http::crawler_router()
}
