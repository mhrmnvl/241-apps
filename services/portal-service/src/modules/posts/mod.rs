mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;
use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::PgPool;

use crate::shared::visibility::PostType;
use crate::state::PortalState;

#[allow(dead_code, reason = "consumed by homepage module")]
pub use domain::{PostDetailDto, PostMetaRecord, PostSummaryDto};
pub(crate) use http::PostsApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

#[allow(dead_code, reason = "consumed by homepage module and scheduler")]
pub async fn find_latest_public(
    state: &PortalState,
    post_type: PostType,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<PostSummaryDto>, AppError> {
    use_cases::discovery::find_latest_public(state, post_type, limit, now).await
}

#[allow(dead_code, reason = "consumed by homepage module and scheduler")]
pub async fn search_public(
    state: &PortalState,
    query: &str,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<PostSummaryDto>, AppError> {
    use_cases::discovery::search_public(state, query, limit, now).await
}

#[allow(dead_code, reason = "consumed by homepage module and scheduler")]
pub async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> Result<Vec<(PostType, String, DateTime<Utc>)>, AppError> {
    use_cases::discovery::find_visible_for_sitemap(pool, now).await
}

#[allow(dead_code, reason = "consumed by homepage module and scheduler")]
pub async fn find_public_meta(
    pool: &PgPool,
    post_type: PostType,
    slug: &str,
    now: DateTime<Utc>,
) -> Result<Option<PostMetaRecord>, AppError> {
    use_cases::discovery::find_public_meta(pool, post_type, slug, now).await
}

#[allow(dead_code, reason = "consumed by homepage module and scheduler")]
pub async fn normalize_due_scheduled(pool: &PgPool, now: DateTime<Utc>) -> Result<u64, AppError> {
    use_cases::lifecycle_delete::normalize_due_scheduled(pool, now).await
}
