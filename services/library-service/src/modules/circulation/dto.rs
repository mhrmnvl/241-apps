use service_kit::pagination::SortOrder;
use uuid::Uuid;

use super::domain::{LoanSortBy, LoanStatus};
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
