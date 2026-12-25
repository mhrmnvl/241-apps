use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use platform_core::sql::contains_pattern;
use sqlx::PgPool;

use crate::modules::assets::domain::{AssetListQuery, InventoryAssetDto};
use crate::modules::assets::repo;
use crate::modules::assets::repo::asset_queries::AssetFilter;
use crate::modules::reference_data::domain::parse_optional_uuid_filter;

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
        keyword_pattern: contains_pattern(query.keyword.as_deref()),
        category_id: parse_optional_uuid_filter("categoryId", query.category_id.as_deref())?,
        location_id: parse_optional_uuid_filter("locationId", query.location_id.as_deref())?,
        status_id: parse_optional_uuid_filter("statusId", query.status_id.as_deref())?,
        condition_id: parse_optional_uuid_filter("conditionId", query.condition_id.as_deref())?,
        funding_source_id: parse_optional_uuid_filter(
            "fundingSourceId",
            query.funding_source_id.as_deref(),
        )?,
    };
    let mut conn = pool.acquire().await?;
    let (items, total) = repo::asset_queries::list_assets(
        &mut conn,
        &filter,
        page,
        query.include_units.unwrap_or(true),
    )
    .await?;
    Ok((items, total, page.page, page.limit))
}
