use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::super::domain::{
    PageMetaRecord, PublicNavItemDto, PublicPageDto, PublicSearchPageItemDto, escape_like_pattern,
    to_public_nav_item_dto, to_public_page_dto, to_search_item_dto,
};
use super::super::repo::{public_pages, slugs};
use super::cached_public;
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
    cached_public(&state.public_cache, "public:navigation", || async {
        let rows = public_pages::list_public_nav_items(&state.pool, Utc::now()).await?;
        Ok(rows
            .into_iter()
            .filter_map(to_public_nav_item_dto)
            .collect())
    })
    .await
}

async fn resolve_public_page_db(
    state: &PortalState,
    slug: &str,
    cache_key: String,
) -> Result<PublicPageLookup, AppError> {
    let now = Utc::now();
    if let Some(row) = public_pages::find_public_page_by_slug(&state.pool, slug, now).await? {
        let dto = to_public_page_dto(row, now);
        if let Ok(json) = serde_json::to_value(CachedPageResolution::Found(Box::new(dto.clone()))) {
            state.public_cache.insert_json(cache_key, json).await;
        }
        return Ok(PublicPageLookup::Found(Box::new(dto)));
    }
    if let Some(current_slug) = slugs::find_redirect_slug(&state.pool, slug, now).await? {
        let location = format!("/portal/public/pages/{current_slug}");
        if let Ok(json) = serde_json::to_value(CachedPageResolution::Redirect {
            location: location.clone(),
        }) {
            state.public_cache.insert_json(cache_key, json).await;
        }
        return Ok(PublicPageLookup::Redirect(location));
    }
    Err(AppError::not_found("Halaman tidak ditemukan"))
}

pub(crate) async fn get_public_page(
    state: &PortalState,
    slug: &str,
) -> Result<PublicPageLookup, AppError> {
    let cache_key = format!("public:pages:detail:{slug}");
    if let Some(cached) = state.public_cache.get_json(&cache_key).await
        && let Ok(parsed) = serde_json::from_value::<CachedPageResolution>(cached)
    {
        return Ok(match parsed {
            CachedPageResolution::Found(dto) => PublicPageLookup::Found(dto),
            CachedPageResolution::Redirect { location } => PublicPageLookup::Redirect(location),
        });
    }
    resolve_public_page_db(state, slug, cache_key).await
}

pub(crate) async fn search_public(
    pool: &PgPool,
    query: &str,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<PublicSearchPageItemDto>, AppError> {
    let Some(pattern) = escape_like_pattern(Some(query)) else {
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
    now: DateTime<Utc>,
) -> Result<Vec<(String, DateTime<Utc>)>, AppError> {
    public_pages::find_visible_for_sitemap(pool, now).await
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    slug: &str,
    now: DateTime<Utc>,
) -> Result<Option<PageMetaRecord>, AppError> {
    public_pages::find_public_meta(pool, slug, now).await
}
