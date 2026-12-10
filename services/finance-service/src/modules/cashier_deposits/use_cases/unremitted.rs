use std::collections::HashSet;

use platform_core::error::AppError;
use uuid::Uuid;

use super::enrich_unremitted_receipts;
use crate::modules::cashier_deposits::domain::normalize_search_pattern;
use crate::modules::cashier_deposits::dto::{ListUnremittedQuery, UnremittedCashReceiptDto};
use crate::modules::cashier_deposits::repo::{ListUnremittedFilter, unremitted};
use crate::platform::student_lookup::StudentSearchQuery;
use crate::shared::enums::CashierDepositSourceType;
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    query: ListUnremittedQuery,
) -> Result<Vec<UnremittedCashReceiptDto>, AppError> {
    if let (Some(from), Some(to)) = (query.from_date, query.to_date)
        && from > to
    {
        return Err(AppError::bad_request("fromDate tidak boleh setelah toDate"));
    }
    let search_pattern = normalize_search_pattern(query.search.as_deref())?;
    let savings_search_user_ids =
        resolve_savings_search_users(state, query.source_type, query.search.as_deref()).await;

    let filter = ListUnremittedFilter {
        source_type: query.source_type,
        received_by: query.received_by,
        cash_account_id: query.cash_account_id,
        from_date: query.from_date,
        to_date: query.to_date,
        search_pattern,
        savings_search_user_ids,
    };

    let rows = unremitted::find_unremitted(&state.pool, &filter).await?;
    let enriched = enrich_unremitted_receipts(state, rows).await;
    Ok(enriched
        .into_iter()
        .map(UnremittedCashReceiptDto::from)
        .collect())
}

async fn resolve_savings_search_users(
    state: &FinanceState,
    source_type: Option<CashierDepositSourceType>,
    raw_search: Option<&str>,
) -> Option<Vec<Uuid>> {
    let trimmed = raw_search.map(str::trim).filter(|s| !s.is_empty())?;
    if source_type.is_some_and(|t| t != CashierDepositSourceType::SavingsDeposit) {
        return None;
    }
    let query = StudentSearchQuery {
        search: Some(trimmed.to_owned()),
        limit: Some(200),
        ..StudentSearchQuery::default()
    };
    match state.student_lookup.search_students(&query).await {
        Ok(rows) if !rows.is_empty() => {
            let unique: HashSet<Uuid> = rows.into_iter().map(|r| r.user_id).collect();
            Some(unique.into_iter().collect())
        }
        _ => None,
    }
}
