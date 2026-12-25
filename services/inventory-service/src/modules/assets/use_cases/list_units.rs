use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use sqlx::PgPool;

use crate::modules::assets::domain::{AssetUnitListQuery, InventoryAssetUnitDto};
use crate::modules::assets::repo;

pub(in crate::modules::assets) async fn execute(
    pool: &PgPool,
    query: AssetUnitListQuery,
) -> Result<(Vec<InventoryAssetUnitDto>, i64, i64, i64), AppError> {
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let mut conn = pool.acquire().await?;
    let (items, total) =
        repo::unit_queries::list_units(&mut conn, query.lendable, query.search.as_deref(), page)
            .await?;
    Ok((items, total, page.page, page.limit))
}
