use chrono::Utc;
use platform_core::error::AppError;
use platform_core::response::PaginatedResponse;
use serde::{Deserialize, Serialize};

use super::super::domain::{
    AnnouncementScope, PostDetailDto, PostSummaryDto, PublicPostListQuery, escape_like_pattern,
    normalize_pagination,
};
use super::super::repo::public_queries::{self, PublicPostFilter};
use super::super::repo::slugs;
use super::{cached_public, hydrate_public_detail, hydrate_summary_list};
use crate::shared::visibility::PostType;
use crate::state::PortalState;

#[derive(Serialize, Deserialize)]
struct CachedPostPage {
    data: Vec<PostSummaryDto>,
    total: i64,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind")]
enum CachedPostResolution {
    Found(Box<PostDetailDto>),
    Redirect { location: String },
}

pub(crate) enum PublicPostLookup {
    Found(Box<PostDetailDto>),
    Redirect(String),
}

fn normalize_opt(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn public_list_cache_key(
    post_type: PostType,
    page: i64,
    limit: i64,
    category_slug: Option<&str>,
    tag_slug: Option<&str>,
    scope: AnnouncementScope,
    search: Option<&str>,
) -> String {
    let payload = serde_json::to_string(&(
        post_type.as_str(),
        page,
        limit,
        category_slug,
        tag_slug,
        scope.as_str(),
        search,
    ))
    .unwrap_or_default();
    format!("public:posts:list:{payload}")
}

pub(crate) async fn list_public_posts(
    state: &PortalState,
    query: PublicPostListQuery,
) -> Result<PaginatedResponse<PostSummaryDto>, AppError> {
    let (page, limit, offset) = normalize_pagination(query.page, query.limit, 10, 50);
    let category_slug = normalize_opt(query.category_slug.as_deref());
    let tag_slug = normalize_opt(query.tag_slug.as_deref());
    let scope = query.scope.unwrap_or_default();
    let search_trimmed = normalize_opt(query.search.as_deref());
    let search_pattern = escape_like_pattern(search_trimmed.as_deref());
    let cache_key = public_list_cache_key(
        query.post_type,
        page,
        limit,
        category_slug.as_deref(),
        tag_slug.as_deref(),
        scope,
        search_trimmed.as_deref(),
    );

    let page_data = cached_public(&state.public_cache, &cache_key, || async {
        let filter = PublicPostFilter {
            post_type: query.post_type,
            category_slug: category_slug.as_deref(),
            tag_slug: tag_slug.as_deref(),
            scope,
            search_pattern: search_pattern.as_deref(),
        };
        let (rows, total) =
            public_queries::find_public_posts(&state.pool, &filter, Utc::now(), limit, offset)
                .await?;
        let data = hydrate_summary_list(state, rows).await?;
        Ok(CachedPostPage { data, total })
    })
    .await?;

    Ok(PaginatedResponse::new(
        page_data.data,
        page_data.total,
        page,
        limit,
    ))
}

async fn resolve_public_post_db(
    state: &PortalState,
    post_type: PostType,
    slug: &str,
    cache_key: String,
) -> Result<PublicPostLookup, AppError> {
    let now = Utc::now();
    if let Some(row) =
        public_queries::find_public_post_by_slug(&state.pool, post_type, slug, now).await?
    {
        let dto = hydrate_public_detail(state, row, now).await?;
        if let Ok(json) = serde_json::to_value(CachedPostResolution::Found(Box::new(dto.clone()))) {
            state.public_cache.insert_json(cache_key, json).await;
        }
        return Ok(PublicPostLookup::Found(Box::new(dto)));
    }
    if let Some(current_slug) = slugs::find_redirect_slug(&state.pool, post_type, slug, now).await?
    {
        let location = format!(
            "/portal/public/posts/{}/{current_slug}",
            post_type.as_public_path()
        );
        if let Ok(json) = serde_json::to_value(CachedPostResolution::Redirect {
            location: location.clone(),
        }) {
            state.public_cache.insert_json(cache_key, json).await;
        }
        return Ok(PublicPostLookup::Redirect(location));
    }
    Err(AppError::not_found("Konten tidak ditemukan"))
}

pub(crate) async fn get_public_post(
    state: &PortalState,
    raw_type: &str,
    slug: &str,
) -> Result<PublicPostLookup, AppError> {
    let post_type = PostType::from_public_path(raw_type)
        .ok_or_else(|| AppError::not_found("Konten tidak ditemukan"))?;
    let cache_key = format!("public:posts:detail:{}:{slug}", post_type.as_public_path());
    if let Some(cached) = state.public_cache.get_json(&cache_key).await
        && let Ok(parsed) = serde_json::from_value::<CachedPostResolution>(cached)
    {
        return Ok(match parsed {
            CachedPostResolution::Found(dto) => PublicPostLookup::Found(dto),
            CachedPostResolution::Redirect { location } => PublicPostLookup::Redirect(location),
        });
    }
    resolve_public_post_db(state, post_type, slug, cache_key).await
}

pub(crate) async fn get_related_posts(
    state: &PortalState,
    raw_type: &str,
    slug: &str,
) -> Result<Vec<PostSummaryDto>, AppError> {
    let post_type = PostType::from_public_path(raw_type)
        .ok_or_else(|| AppError::not_found("Konten tidak ditemukan"))?;
    let cache_key = format!("public:posts:related:{}:{slug}", post_type.as_public_path());
    cached_public(&state.public_cache, &cache_key, || async {
        let now = Utc::now();
        let anchor = public_queries::find_public_post_by_slug(&state.pool, post_type, slug, now)
            .await?
            .ok_or_else(|| AppError::not_found("Konten tidak ditemukan"))?;
        let related = public_queries::find_related_public_posts(
            &state.pool,
            post_type,
            anchor.id,
            anchor.category_id,
            now,
        )
        .await?;
        hydrate_summary_list(state, related).await
    })
    .await
}
