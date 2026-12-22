use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::sql::contains_pattern;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::super::domain::{
    PageMetaRecord, PublicNavItemDto, PublicPageDto, PublicSearchPageItemDto,
    to_public_nav_item_dto, to_public_page_dto, to_search_item_dto,
};
use super::super::repo::{public_pages, slugs};
use crate::state::PortalState;

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind")]
enum CachedPageResolution {
    Found(Box<PublicPageDto>),
    Redirect { location: String },
}

pub(crate) enum PublicPageLookup {
    Found(Box<PublicPageDto>),
    Redirect(String),
}

pub(crate) async fn list_public_navigation(
    state: &PortalState,
) -> Result<Vec<PublicNavItemDto>, AppError> {
    state
        .public_cache
        .get_or_load("public:navigation".to_owned(), || async {
            let rows = public_pages::list_public_nav_items(&state.pool, Timestamp::now()).await?;
            Ok(rows
                .into_iter()
                .filter_map(to_public_nav_item_dto)
                .collect())
        })
        .await
}

pub(crate) async fn get_public_page(
    state: &PortalState,
    slug: &str,
) -> Result<PublicPageLookup, AppError> {
    let cache_key = format!("public:pages:detail:{slug}");
    let resolved = state
        .public_cache
        .get_or_load(cache_key, || async {
            let now = Timestamp::now();
            if let Some(row) =
                public_pages::find_public_page_by_slug(&state.pool, slug, now).await?
            {
                let dto = to_public_page_dto(row, now);
                return Ok(CachedPageResolution::Found(Box::new(dto)));
            }
            if let Some(current_slug) = slugs::find_redirect_slug(&state.pool, slug, now).await? {
                let location = format!("/portal/public/pages/{current_slug}");
                return Ok(CachedPageResolution::Redirect { location });
            }
            Err(AppError::not_found("Halaman tidak ditemukan"))
        })
        .await?;
    Ok(match resolved {
        CachedPageResolution::Found(dto) => PublicPageLookup::Found(dto),
        CachedPageResolution::Redirect { location } => PublicPageLookup::Redirect(location),
    })
}

pub(crate) async fn search_public(
    pool: &PgPool,
    query: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<PublicSearchPageItemDto>, AppError> {
    let Some(pattern) = contains_pattern(Some(query)) else {
        return Ok(Vec::new());
    };
    let bounded = limit.clamp(1, 50);
    let rows = public_pages::search_public_pages(pool, &pattern, bounded, now).await?;
    Ok(rows
        .into_iter()
        .map(|row| to_search_item_dto(row, now))
        .collect())
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(String, Timestamp)>, AppError> {
    public_pages::find_visible_for_sitemap(pool, now).await
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    slug: &str,
    now: Timestamp,
) -> Result<Option<PageMetaRecord>, AppError> {
    public_pages::find_public_meta(pool, slug, now).await
}
