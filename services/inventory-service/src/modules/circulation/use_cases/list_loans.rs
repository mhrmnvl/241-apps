use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use sqlx::PgPool;

use crate::modules::circulation::domain::{
    InventoryLoanDto, LoanListQuery, parse_optional_status_id,
};
use crate::modules::circulation::repo;
use crate::modules::circulation::repo::loan_queries::LoanFilter;
use crate::modules::reference_data::domain::ilike_pattern;

pub(in crate::modules::circulation) async fn execute(
    pool: &PgPool,
    query: LoanListQuery,
) -> Result<(Vec<InventoryLoanDto>, i64, i64, i64), AppError> {
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = LoanFilter {
        keyword_pattern: ilike_pattern(query.keyword.as_deref()),
        status_id: parse_optional_status_id(query.status_id.as_deref())?,
        requester_id: query.requester_id,
    };
    let mut conn = pool.acquire().await?;
    let (items, total) = repo::loan_queries::list_loans(&mut conn, &filter, page).await?;
    Ok((items, total, page.page, page.limit))
}
