mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;
use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::PgPool;

use crate::state::PortalState;

pub use domain::{AgendaMetaRecord, AgendaSummaryDto};
pub(crate) use http::AgendaApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

pub async fn find_upcoming(
    pool: &PgPool,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<AgendaSummaryDto>, AppError> {
    use_cases::public_reads::find_upcoming(pool, limit, now).await
}

pub async fn search_public(
    pool: &PgPool,
    query: &str,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<Vec<AgendaSummaryDto>, AppError> {
    use_cases::public_reads::search_public(pool, query, limit, now).await
}

pub async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> Result<Vec<(String, DateTime<Utc>)>, AppError> {
    use_cases::public_reads::find_visible_for_sitemap(pool, now).await
}

pub async fn find_public_meta(
    pool: &PgPool,
    slug: &str,
    now: DateTime<Utc>,
) -> Result<Option<AgendaMetaRecord>, AppError> {
    use_cases::public_reads::find_public_meta(pool, slug, now).await
}

pub async fn normalize_due_scheduled(pool: &PgPool, now: DateTime<Utc>) -> Result<u64, AppError> {
    use_cases::lifecycle::normalize_due_scheduled(pool, now).await
}
