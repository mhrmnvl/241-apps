use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use platform_core::response::PaginatedResponse;
use platform_core::sql::contains_pattern;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::super::domain::{
    AgendaMetaRecord, AgendaSummaryDto, PublicAgendaListQuery, to_summary_dto,
};
use super::super::repo::public as public_repo;
use crate::state::PortalState;

#[derive(Serialize, Deserialize)]
struct CachedAgendaPage {
    data: Vec<AgendaSummaryDto>,
    total: i64,
}

pub(crate) async fn list_public_agendas(
    state: &PortalState,
    query: PublicAgendaListQuery,
) -> Result<PaginatedResponse<AgendaSummaryDto>, AppError> {
    let scope = query.scope.unwrap_or_default();
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: query.page,
        limit: query.limit.or(Some(10)),
    }
    .validated()?;
    let cache_key = format!("public:agenda:list:{}:{page}:{limit}", scope.as_str());
    let page_data = state
        .public_cache
        .get_or_load(cache_key, || async {
            let now = Timestamp::now();
            let (rows, total) =
                public_repo::find_public_agendas(&state.pool, scope, now, limit, offset).await?;
            let data = rows
                .into_iter()
                .map(|row| to_summary_dto(row, now))
                .collect();
            Ok::<_, AppError>(CachedAgendaPage { data, total })
        })
        .await?;
    Ok(PaginatedResponse::new(
        page_data.data,
        page_data.total,
        page,
        limit,
    ))
}

pub(crate) async fn get_public_agenda(
    state: &PortalState,
    slug: &str,
) -> Result<AgendaSummaryDto, AppError> {
    let cache_key = format!("public:agenda:detail:{slug}");
    state
        .public_cache
        .get_or_load(cache_key, || async {
            let now = Timestamp::now();
            let row = public_repo::find_public_agenda_by_slug(&state.pool, slug, now)
                .await?
                .ok_or_else(|| AppError::not_found("AGENDA_NOT_FOUND"))?;
            Ok(to_summary_dto(row, now))
        })
        .await
}

pub(crate) async fn find_upcoming(
    pool: &PgPool,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<AgendaSummaryDto>, AppError> {
    let bounded = limit.clamp(1, 50);
    let rows = public_repo::find_upcoming(pool, bounded, now).await?;
    Ok(rows
        .into_iter()
        .map(|row| to_summary_dto(row, now))
        .collect())
}

pub(crate) async fn search_public(
    pool: &PgPool,
    query: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<AgendaSummaryDto>, AppError> {
    let Some(pattern) = contains_pattern(Some(query)) else {
        return Ok(Vec::new());
    };
    let bounded = limit.clamp(1, 50);
    let rows = public_repo::search_public(pool, &pattern, bounded, now).await?;
    Ok(rows
        .into_iter()
        .map(|row| to_summary_dto(row, now))
        .collect())
}

pub(crate) async fn find_visible_for_sitemap(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<(String, Timestamp)>, AppError> {
    public_repo::find_visible_for_sitemap(pool, now).await
}

pub(crate) async fn find_public_meta(
    pool: &PgPool,
    slug: &str,
    now: Timestamp,
) -> Result<Option<AgendaMetaRecord>, AppError> {
    public_repo::find_public_meta(pool, slug, now).await
}
