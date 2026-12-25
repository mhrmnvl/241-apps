use jiff::Timestamp;
use platform_core::error::AppError;

use super::super::domain::{
    MIN_SEARCH_QUERY_LEN, PublicSearchQuery, PublicSearchResponseDto, SEARCH_GROUP_LIMIT,
    normalize_search_query,
};
use crate::modules::{agenda, gallery, pages, posts};
use crate::state::PortalState;

pub(crate) async fn search_public(
    state: &PortalState,
    query: PublicSearchQuery,
) -> Result<PublicSearchResponseDto, AppError> {
    let trimmed = normalize_search_query(query.search.as_deref())?;
    if trimmed.chars().count() < MIN_SEARCH_QUERY_LEN {
        return Ok(PublicSearchResponseDto::empty());
    }
    let cache_key = format!("public:search:{trimmed}");
    state
        .public_cache
        .get_or_load(cache_key, || async {
            let now = Timestamp::now();
            let (posts_hits, pages_hits, agendas_hits, albums_hits) = tokio::try_join!(
                posts::search_public(state, &trimmed, SEARCH_GROUP_LIMIT, now),
                pages::search_public(&state.pool, &trimmed, SEARCH_GROUP_LIMIT, now),
                agenda::search_public(&state.pool, &trimmed, SEARCH_GROUP_LIMIT, now),
                gallery::search_public_albums(&state.pool, &trimmed, SEARCH_GROUP_LIMIT, now),
            )?;
            Ok(PublicSearchResponseDto {
                posts: posts_hits,
                pages: pages_hits,
                agendas: agendas_hits,
                albums: albums_hits,
            })
        })
        .await
}
