use platform_core::error::AppError;
use platform_core::response::PaginatedResponse;
use uuid::Uuid;

use crate::modules::me_finance::dto::MePaymentsQuery;
use crate::modules::payments::dto::{ListPaymentsQuery, StudentPaymentDto};
use crate::modules::payments::list_payments;
use crate::state::FinanceState;

pub(in crate::modules::me_finance) async fn execute(
    state: &FinanceState,
    user_id: Uuid,
    query: MePaymentsQuery,
) -> Result<PaginatedResponse<StudentPaymentDto>, AppError> {
    list_payments(
        state,
        ListPaymentsQuery {
            page: query.page,
            limit: query.limit,
            sort_by: query.sort_by,
            sort_order: query.sort_order,
            payer_user_id: Some(user_id),
            from_date: query.from_date,
            to_date: query.to_date,
            cash_account_id: None,
            status: query.status,
            grade_id: None,
            search: None,
        },
    )
    .await
}
