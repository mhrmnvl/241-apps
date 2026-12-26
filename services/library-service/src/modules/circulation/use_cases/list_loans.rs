use jiff::tz::TimeZone;
use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use service_kit::time::today_jakarta;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::circulation::domain::BookLoan;
use crate::modules::circulation::dto::ListLoansFilter;
use crate::modules::circulation::repo::queries;

#[derive(Debug, Clone)]
pub struct PagedLoans {
    pub items: Vec<BookLoan>,
    pub total: i64,
}

pub async fn list_loans(
    pool: &PgPool,
    tz: &TimeZone,
    filter: &ListLoansFilter,
    page: NormalizedPagination,
) -> Result<PagedLoans, AppError> {
    let today = today_jakarta(tz);
    let (items, total) = queries::list_paged(pool, filter, today, page).await?;
    Ok(PagedLoans { items, total })
}

pub async fn get_loan(pool: &PgPool, tz: &TimeZone, id: Uuid) -> Result<BookLoan, AppError> {
    queries::find_by_id(pool, id, today_jakarta(tz)).await
}
