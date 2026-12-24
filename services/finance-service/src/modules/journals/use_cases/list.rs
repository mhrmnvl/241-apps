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
    if let (Some(from), Some(to)) = (query.date_from, query.date_to)
        && from > to
    {
        return Err(AppError::bad_request("FROM_DATE_AFTER_TO_DATE"));
    }

    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;

    let search_pattern = contains_pattern(query.search.as_deref());

    let filter = ListJournalsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        date_from: query.date_from,
        date_to: query.date_to,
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
