use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use sqlx::PgPool;

use crate::modules::circulation::domain::{HistoryListQuery, InventoryHistoryDto};
use crate::modules::circulation::repo;
use crate::modules::reference_data::domain::parse_optional_uuid_filter;

pub(in crate::modules::circulation) async fn execute(
    pool: &PgPool,
    query: HistoryListQuery,
) -> Result<(Vec<InventoryHistoryDto>, i64, i64, i64), AppError> {
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let unit_id = parse_optional_uuid_filter("unitId", query.unit_id.as_deref())?;
    let mut conn = pool.acquire().await?;
    let (items, total) = repo::history_queries::list_histories(&mut conn, unit_id, page).await?;
    Ok((items, total, page.page, page.limit))
}
