use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::PgPool;

use super::super::domain::{PostMetaRecord, PostSummaryDto, escape_like_pattern};
use super::super::repo::discovery_queries;
use super::hydrate_summary_list;
use crate::shared::visibility::PostType;
use crate::state::PortalState;

pub(crate) async fn find_latest_public(
    state: &PortalState,
    post_type: PostType,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<PostSummaryDto>, AppError> {
    let bounded = limit.clamp(1, 50);
    let rows =
        discovery_queries::find_latest_public_posts(&state.pool, post_type, bounded, now).await?;
    hydrate_summary_list(state, rows).await
}

pub(crate) async fn search_public(
    state: &PortalState,
    query: &str,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<PostSummaryDto>, AppError> {
    let Some(pattern) = escape_like_pattern(Some(query)) else {
        return Ok(Vec::new());
    };
    let bounded = limit.clamp(1, 50);
    let rows = discovery_queries::search_public_posts(&state.pool, &pattern, bounded, now).await?;
    hydrate_summary_list(state, rows).await
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> Result<Vec<(PostType, String, DateTime<Utc>)>, AppError> {
    discovery_queries::find_visible_for_sitemap(pool, now).await
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    post_type: PostType,
    slug: &str,
    now: DateTime<Utc>,
) -> Result<Option<PostMetaRecord>, AppError> {
    discovery_queries::find_public_meta(pool, post_type, slug, now).await
}
