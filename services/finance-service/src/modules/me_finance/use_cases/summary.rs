use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use uuid::Uuid;

use crate::modules::bills::get_payer_receivables_summary;
use crate::modules::me_finance::dto::MeFinanceSummaryDto;
use crate::modules::payments::dto::{ListPaymentsQuery, PaymentSortBy};
use crate::modules::payments::{get_payer_payment_summary, list_payments};
use crate::modules::savings::find_account_by_user_id;
use crate::shared::date::today_jakarta;
use crate::shared::enums::PaymentStatus;
use crate::state::FinanceState;

const RECENT_PAYMENTS_LIMIT: i64 = 5;

pub(in crate::modules::me_finance) async fn execute(
    state: &FinanceState,
    user_id: Uuid,
) -> Result<MeFinanceSummaryDto, AppError> {
    let today = today_jakarta(&state.tz);
    let receivables = get_payer_receivables_summary(&state.pool, user_id, today).await?;
    let payment_summary = get_payer_payment_summary(&state.pool, user_id).await?;
    let recent_page = list_payments(
        state,
        ListPaymentsQuery {
            page: Some(1),
            limit: Some(RECENT_PAYMENTS_LIMIT),
            sort_by: Some(PaymentSortBy::PaymentDate),
            sort_order: Some(SortOrder::Desc),
            payer_user_id: Some(user_id),
            status: Some(PaymentStatus::Posted),
            ..ListPaymentsQuery::default()
        },
    )
    .await?;
    let savings_account = find_account_by_user_id(&state.pool, user_id).await?;

    Ok(MeFinanceSummaryDto {
        running_installment_remaining: receivables.running_installment_remaining,
        overdue_amount: receivables.overdue_amount,
        total_remaining: receivables.total_remaining,
        unpaid_bill_count: receivables.unpaid_bill_count,
        total_paid_amount: payment_summary.total_posted_amount,
        payment_count: payment_summary.posted_count,
        recent_payments: recent_page.data,
        savings_account_id: savings_account.as_ref().map(|acc| acc.id),
        savings_balance: savings_account.map_or(0, |acc| acc.current_balance),
    })
}
