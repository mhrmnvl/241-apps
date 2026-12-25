use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::PaginatedResponse;

use crate::modules::payments::dto::{ListPaymentsQuery, StudentPaymentDto};
use crate::modules::payments::repo::{ListPaymentsFilter, reader};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    query: ListPaymentsQuery,
) -> Result<PaginatedResponse<StudentPaymentDto>, AppError> {
    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;

    let filter = ListPaymentsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        payer_user_id: query.payer_user_id,
        from_date: query.from_date,
        to_date: query.to_date,
        cash_account_id: query.cash_account_id,
        status: query.status,
    };

    let (rows, total) = reader::find_paginated(&state.pool, &filter).await?;
    let items = rows.into_iter().map(StudentPaymentDto::from).collect();
    Ok(PaginatedResponse::new(
        items,
        total,
        pagination.page,
        pagination.limit,
    ))
}
