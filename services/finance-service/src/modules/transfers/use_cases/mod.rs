pub(in crate::modules::transfers) mod create_cash;
pub(in crate::modules::transfers) mod create_fund;
pub(in crate::modules::transfers) mod list_cash;
pub(in crate::modules::transfers) mod list_fund;
pub(in crate::modules::transfers) mod void_cash;
pub(in crate::modules::transfers) mod void_fund;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams, SortOrder};
use serde_json::Value;
use uuid::Uuid;

use crate::modules::transfers::dto::ListTransfersQuery;
use crate::modules::transfers::repo::ListTransfersFilter;
use crate::state::FinanceState;

pub(super) fn build_list_filter(
    query: &ListTransfersQuery,
) -> Result<(ListTransfersFilter, NormalizedPagination), AppError> {
    if let (Some(from), Some(to)) = (query.from_date, query.to_date)
        && from > to
    {
        return Err(AppError::bad_request("fromDate tidak boleh setelah toDate"));
    }
    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ListTransfersFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        from_date: query.from_date,
        to_date: query.to_date,
        status: query.status,
        cash_account_id: query.cash_account_id,
        fund_id: query.fund_id,
    };
    Ok((filter, pagination))
}

pub(super) async fn write_transfer_audit(
    state: &FinanceState,
    actor_id: Uuid,
    action: &str,
    resource: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: resource.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
