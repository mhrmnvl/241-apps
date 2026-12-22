use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::sql::contains_pattern;
use sqlx::PgPool;

use super::super::domain::{PostMetaRecord, PostSummaryDto};
use super::super::repo::discovery_queries;
use super::hydrate_summary_list;
use crate::shared::visibility::PostType;
use crate::state::PortalState;

pub(crate) async fn find_latest_public(
    state: &PortalState,
    post_type: PostType,
    limit: i64,
    now: Timestamp,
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
    now: Timestamp,
) -> Result<Vec<PostSummaryDto>, AppError> {
    let Some(pattern) = contains_pattern(Some(query)) else {
        return Ok(Vec::new());
    };
    let bounded = limit.clamp(1, 50);
    let rows = discovery_queries::search_public_posts(&state.pool, &pattern, bounded, now).await?;
    hydrate_summary_list(state, rows).await
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(PostType, String, Timestamp)>, AppError> {
    discovery_queries::find_visible_for_sitemap(pool, now).await
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    post_type: PostType,
    slug: &str,
    now: Timestamp,
) -> Result<Option<PostMetaRecord>, AppError> {
    discovery_queries::find_public_meta(pool, post_type, slug, now).await
}
