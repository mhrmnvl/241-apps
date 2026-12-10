use platform_core::error::AppError;
use platform_core::response::PaginatedResponse;
use uuid::Uuid;

use crate::modules::bills::dto::{ListBillsQuery, StudentBillDto};
use crate::modules::bills::list_bills;
use crate::modules::me_finance::dto::MeBillsQuery;
use crate::state::FinanceState;

pub(in crate::modules::me_finance) async fn execute(
    state: &FinanceState,
    user_id: Uuid,
    query: MeBillsQuery,
) -> Result<PaginatedResponse<StudentBillDto>, AppError> {
    list_bills(
        state,
        ListBillsQuery {
            page: query.page,
            limit: query.limit,
            sort_by: query.sort_by,
            sort_order: query.sort_order,
            payer_user_id: Some(user_id),
            status: query.status,
            overdue_only: query.overdue_only,
            academic_year_id: query.academic_year_id,
            ..ListBillsQuery::default()
        },
    )
    .await
}
