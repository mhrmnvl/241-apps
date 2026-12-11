use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, SortOrder};
use platform_core::time::today_jakarta;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::circulation::domain::{BookLoan, LoanSortBy, LoanStatus};
use crate::modules::circulation::repo::queries;
use crate::modules::policy::domain::BorrowerType;

#[derive(Debug, Clone)]
pub struct ListLoansFilter {
    pub status: Option<LoanStatus>,
    pub overdue_only: bool,
    pub borrower_user_id: Option<Uuid>,
    pub borrower_type: Option<BorrowerType>,
    pub search: Option<String>,
    pub sort_by: LoanSortBy,
    pub sort_order: SortOrder,
}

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
