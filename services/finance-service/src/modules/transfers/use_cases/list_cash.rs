use platform_core::error::AppError;
use platform_core::response::PaginatedResponse;

use super::build_list_filter;
use crate::modules::transfers::dto::{CashTransferDto, ListTransfersQuery};
use crate::modules::transfers::repo::cash_repo;
use crate::state::FinanceState;

pub(in crate::modules::transfers) async fn execute(
    state: &FinanceState,
    query: ListTransfersQuery,
) -> Result<PaginatedResponse<CashTransferDto>, AppError> {
    let (filter, pagination) = build_list_filter(&query)?;
    let (records, total) = cash_repo::find_paginated(&state.pool, &filter).await?;
    let items = records.into_iter().map(CashTransferDto::from).collect();
    Ok(PaginatedResponse::new(
        items,
        total,
        pagination.page,
        pagination.limit,
    ))
}
