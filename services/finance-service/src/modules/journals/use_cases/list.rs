use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::PaginatedResponse;

use crate::modules::journals::dto::{JournalEntryDto, ListJournalsQuery};
use crate::modules::journals::repo::ListJournalsFilter;
use crate::modules::journals::repo::reader::find_paginated;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    query: ListJournalsQuery,
) -> Result<PaginatedResponse<JournalEntryDto>, AppError> {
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

    let search_pattern = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(escape_like_pattern);

    let filter = ListJournalsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        from_date: query.from_date,
        to_date: query.to_date,
        source_type: query.source_type,
        status: query.status,
        fund_id: query.fund_id,
        account_id: query.account_id,
        search_pattern,
    };

    let (items, total) = find_paginated(&state.pool, &filter).await?;
    Ok(PaginatedResponse::new(
        items,
        total,
        pagination.page,
        pagination.limit,
    ))
}

fn escape_like_pattern(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len() + 2);
    escaped.push('%');
    for ch in raw.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('%');
    escaped
}
