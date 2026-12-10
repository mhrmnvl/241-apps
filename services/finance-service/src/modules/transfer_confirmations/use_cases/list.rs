use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use platform_core::response::PaginatedResponse;

use crate::modules::transfer_confirmations::domain::normalize_search_pattern;
use crate::modules::transfer_confirmations::dto::{
    ListTransferConfirmationsQuery, TransferConfirmationDto,
};
use crate::modules::transfer_confirmations::repo::{ListConfirmationsFilter, reader};
use crate::state::FinanceState;

pub(in crate::modules::transfer_confirmations) async fn execute(
    state: &FinanceState,
    query: ListTransferConfirmationsQuery,
) -> Result<PaginatedResponse<TransferConfirmationDto>, AppError> {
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

    let filter = ListConfirmationsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        payer_user_id: query.payer_user_id,
        status: query.status,
        target_cash_account_id: query.target_cash_account_id,
        from_date: query.from_date,
        to_date: query.to_date,
        search_pattern,
    };

    let (rows, total) = reader::find_paginated(&state.pool, &filter).await?;
    let items = rows
        .into_iter()
        .map(TransferConfirmationDto::from)
        .collect();
    Ok(PaginatedResponse::new(
        items,
        total,
        pagination.page,
        pagination.limit,
    ))
}
