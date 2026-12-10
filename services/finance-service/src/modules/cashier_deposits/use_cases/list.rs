use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use platform_core::response::PaginatedResponse;

use super::enrich_cashier_deposits;
use crate::modules::cashier_deposits::domain::normalize_search_pattern;
use crate::modules::cashier_deposits::dto::{CashierDepositDto, ListCashierDepositsQuery};
use crate::modules::cashier_deposits::repo::{ListDepositsFilter, reader};
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    query: ListCashierDepositsQuery,
) -> Result<PaginatedResponse<CashierDepositDto>, AppError> {
    if let (Some(from), Some(to)) = (query.from_date, query.to_date)
        && from > to
    {
        return Err(AppError::bad_request("fromDate tidak boleh setelah toDate"));
    }
    let search_pattern = normalize_search_pattern(query.search.as_deref())?;
    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();

    let filter = ListDepositsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        status: query.status,
        submitted_by: query.submitted_by,
        from_date: query.from_date,
        to_date: query.to_date,
        search_pattern,
    };

    let (rows, total) = reader::find_paginated(&state.pool, &filter).await?;
    let enriched = enrich_cashier_deposits(state, rows).await;
    let items = enriched.into_iter().map(CashierDepositDto::from).collect();
    Ok(PaginatedResponse::new(
        items,
        total,
        pagination.page,
        pagination.limit,
    ))
}
