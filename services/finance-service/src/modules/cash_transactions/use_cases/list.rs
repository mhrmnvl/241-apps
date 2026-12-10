use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::PaginatedResponse;

use crate::modules::cash_transactions::domain::MAX_SEARCH_LEN;
use crate::modules::cash_transactions::dto::{CashTransactionDto, ListCashTransactionsQuery};
use crate::modules::cash_transactions::repo::{ListCashTransactionsFilter, reader};
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    query: ListCashTransactionsQuery,
) -> Result<PaginatedResponse<CashTransactionDto>, AppError> {
    if let (Some(from), Some(to)) = (query.from_date, query.to_date)
        && from > to
    {
        return Err(AppError::bad_request("fromDate tidak boleh setelah toDate"));
    }

    let search_pattern = normalize_search(query.search.as_deref())?;
    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();

    let filter = ListCashTransactionsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        from_date: query.from_date,
        to_date: query.to_date,
        direction: query.direction,
        status: query.status,
        cash_account_id: query.cash_account_id,
        fund_id: query.fund_id,
        category_id: query.category_id,
        search_pattern,
    };

    let (records, total) = reader::find_paginated(&state.pool, &filter).await?;
    let items = records.into_iter().map(CashTransactionDto::from).collect();
    Ok(PaginatedResponse::new(
        items,
        total,
        pagination.page,
        pagination.limit,
    ))
}

fn normalize_search(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LEN {
        return Err(AppError::bad_request(format!(
            "Kata kunci pencarian maksimal {MAX_SEARCH_LEN} karakter"
        )));
    }
    let mut escaped = String::with_capacity(trimmed.len() + 2);
    escaped.push('%');
    for ch in trimmed.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('%');
    Ok(Some(escaped))
}
