use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use sqlx::PgPool;

use crate::modules::assets::domain::{
    AssetListQuery, InventoryAssetDto, parse_optional_uuid_filter,
};
use crate::modules::assets::repo;
use crate::modules::assets::repo::asset_queries::AssetFilter;
use crate::modules::reference_data::domain::ilike_pattern;

pub(in crate::modules::assets) async fn execute(
    pool: &PgPool,
    query: AssetListQuery,
) -> Result<(Vec<InventoryAssetDto>, i64, i64, i64), AppError> {
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = AssetFilter {
        keyword_pattern: ilike_pattern(query.keyword.as_deref()),
        category_id: parse_optional_uuid_filter(query.category_id.as_deref())?,
        location_id: parse_optional_uuid_filter(query.location_id.as_deref())?,
        status_id: parse_optional_uuid_filter(query.status_id.as_deref())?,
        condition_id: parse_optional_uuid_filter(query.condition_id.as_deref())?,
        funding_source_id: parse_optional_uuid_filter(query.funding_source_id.as_deref())?,
    };
    let mut conn = pool.acquire().await?;
    let (items, total) = repo::asset_queries::list_assets(&mut conn, &filter, page).await?;
    Ok((items, total, page.page, page.limit))
}
