use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use platform_core::response::PaginatedResponse;
use platform_core::sql::contains_pattern;
use serde::{Deserialize, Serialize};

use super::super::domain::{AnnouncementScope, PostDetailDto, PostSummaryDto, PublicPostListQuery};
use super::super::repo::public_queries::{self, PublicPostFilter};
use super::super::repo::slugs;
use super::{hydrate_public_detail, hydrate_summary_list};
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
    let page = PaginationParams {
        page: query.page,
        limit: query.limit.or(Some(10)),
    }
    .validated()?;
    let category_slug = normalize_opt(query.category_slug.as_deref());
    let tag_slug = normalize_opt(query.tag_slug.as_deref());
    let scope = query.scope.unwrap_or_default();
    let search_trimmed = normalize_opt(query.search.as_deref());
    let search_pattern = contains_pattern(search_trimmed.as_deref());
    let cache_key = public_list_cache_key(
        query.post_type,
        page.page,
        page.limit,
        category_slug.as_deref(),
        tag_slug.as_deref(),
        scope,
        search_trimmed.as_deref(),
    );

    let page_data = state
        .public_cache
        .get_or_load(cache_key, || async {
            let filter = PublicPostFilter {
                post_type: query.post_type,
                category_slug: category_slug.as_deref(),
                tag_slug: tag_slug.as_deref(),
                scope,
                search_pattern: search_pattern.as_deref(),
            };
            let (rows, total) = public_queries::find_public_posts(
                &state.pool,
                &filter,
                Timestamp::now(),
                page.limit,
                page.offset,
            )
            .await?;
            let data = hydrate_summary_list(state, rows).await?;
            Ok::<_, AppError>(CachedPostPage { data, total })
        })
        .await?;

    Ok(PaginatedResponse::new(
        page_data.data,
        page_data.total,
        page.page,
        page.limit,
    ))
}

pub(crate) async fn get_public_post(
    state: &PortalState,
    raw_type: &str,
    slug: &str,
) -> Result<PublicPostLookup, AppError> {
    let post_type = PostType::from_public_path(raw_type)
        .ok_or_else(|| AppError::not_found("POST_NOT_FOUND"))?;
    let cache_key = format!("public:posts:detail:{}:{slug}", post_type.as_public_path());
    let resolved = state
        .public_cache
        .get_or_load(cache_key, || async {
            let now = Timestamp::now();
            if let Some(row) =
                public_queries::find_public_post_by_slug(&state.pool, post_type, slug, now).await?
            {
                let dto = hydrate_public_detail(state, row, now).await?;
                return Ok(CachedPostResolution::Found(Box::new(dto)));
            }
            if let Some(current_slug) =
                slugs::find_redirect_slug(&state.pool, post_type, slug, now).await?
            {
                let location = format!(
                    "/portal/public/posts/{}/{current_slug}",
                    post_type.as_public_path()
                );
                return Ok(CachedPostResolution::Redirect { location });
            }
            Err(AppError::not_found("POST_NOT_FOUND"))
        })
        .await?;
    Ok(match resolved {
        CachedPostResolution::Found(dto) => PublicPostLookup::Found(dto),
        CachedPostResolution::Redirect { location } => PublicPostLookup::Redirect(location),
    })
}

pub(crate) async fn get_related_posts(
    state: &PortalState,
    raw_type: &str,
    slug: &str,
) -> Result<Vec<PostSummaryDto>, AppError> {
    let post_type = PostType::from_public_path(raw_type)
        .ok_or_else(|| AppError::not_found("POST_NOT_FOUND"))?;
    let cache_key = format!("public:posts:related:{}:{slug}", post_type.as_public_path());
    state
        .public_cache
        .get_or_load(cache_key, || async {
            let now = Timestamp::now();
            let anchor =
                public_queries::find_public_post_by_slug(&state.pool, post_type, slug, now)
                    .await?
                    .ok_or_else(|| AppError::not_found("POST_NOT_FOUND"))?;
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
