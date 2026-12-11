mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;
use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;

use crate::shared::visibility::PostType;
use crate::state::PortalState;

pub use domain::{PostDetailDto, PostMetaRecord, PostSummaryDto};
pub(crate) use http::PostsApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

pub async fn find_latest_public(
    state: &PortalState,
    post_type: PostType,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<PostSummaryDto>, AppError> {
    use_cases::discovery::find_latest_public(state, post_type, limit, now).await
}

pub async fn search_public(
    state: &PortalState,
    query: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<PostSummaryDto>, AppError> {
    use_cases::discovery::search_public(state, query, limit, now).await
}

pub async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(PostType, String, Timestamp)>, AppError> {
    use_cases::discovery::find_visible_for_sitemap(pool, now).await
}

pub async fn find_public_meta(
    pool: &PgPool,
    post_type: PostType,
    slug: &str,
    now: Timestamp,
) -> Result<Option<PostMetaRecord>, AppError> {
    use_cases::discovery::find_public_meta(pool, post_type, slug, now).await
}

pub async fn normalize_due_scheduled(pool: &PgPool, now: Timestamp) -> Result<u64, AppError> {
    use_cases::lifecycle_delete::normalize_due_scheduled(pool, now).await
}
