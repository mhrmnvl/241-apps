use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::me_finance::dto::{MeSavingsListResponse, MeSavingsMetaDto, MeSavingsQuery};
use crate::modules::savings::dto::ListSavingsTransactionsQuery;
use crate::modules::savings::get_savings_for_payer;
use crate::state::FinanceState;

pub(in crate::modules::me_finance) async fn execute(
    state: &FinanceState,
    user_id: Uuid,
    query: MeSavingsQuery,
) -> Result<MeSavingsListResponse, AppError> {
    let page = get_savings_for_payer(
        state,
        user_id,
        ListSavingsTransactionsQuery {
            page: query.page,
            limit: query.limit,
            sort_by: query.sort_by,
            sort_order: query.sort_order,
            tx_type: query.tx_type,
            status: query.status,
            date_from: query.date_from,
            date_to: query.date_to,
        },
    )
    .await?;

    Ok(MeSavingsListResponse::ok(
        page.data,
        MeSavingsMetaDto {
            total: page.total,
            page: page.page,
            limit: page.limit,
            account_id: page.account_id,
            user_id: page.user_id,
            current_balance: page.current_balance,
            is_active: page.is_active,
        },
    ))
}
