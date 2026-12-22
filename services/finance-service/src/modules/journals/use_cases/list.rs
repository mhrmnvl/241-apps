use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::PaginatedResponse;
use platform_core::sql::contains_pattern;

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

    let search_pattern = contains_pattern(query.search.as_deref());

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
