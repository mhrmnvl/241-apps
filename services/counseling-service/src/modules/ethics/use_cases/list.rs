use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;

use crate::modules::ethics::domain::{ListEthicsFilter, PagedEthicsRules};
use crate::modules::ethics::repo;

pub(crate) async fn execute(
    pool: &PgPool,
    filter: &ListEthicsFilter,
    page: NormalizedPagination,
) -> Result<PagedEthicsRules, AppError> {
    let (items, total) = repo::list_paged(pool, filter, page).await?;
    Ok(PagedEthicsRules { items, total })
}
