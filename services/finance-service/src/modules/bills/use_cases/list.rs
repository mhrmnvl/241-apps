use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::PaginatedResponse;

use crate::modules::bills::domain::validate_required_period;
use crate::modules::bills::dto::{ListBillsQuery, StudentBillDto};
use crate::modules::bills::repo::{ListBillsFilter, reader};
use crate::platform::student_lookup::payer_ids_of_grade;
use crate::shared::date::today_jakarta;
use crate::shared::search::search_pattern;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    query: ListBillsQuery,
) -> Result<PaginatedResponse<StudentBillDto>, AppError> {
    if let Some(y) = query.period_year
        && !(2000..=2100).contains(&y)
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "periodYear")
            .with("min", 2000)
            .with("max", 2100));
    }
    if let Some(m) = query.period_month {
        validate_required_period(query.period_year.unwrap_or(2026), m)?;
    }

    let search_pattern = search_pattern(query.search.as_deref())?;
    let grade_payer_ids = payer_ids_of_grade(state.student_lookup.as_ref(), query.grade_id).await?;
    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();

    let filter = ListBillsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        payer_user_id: query.payer_user_id,
        payer_kind: query.payer_kind,
        fund_id: query.fund_id,
        academic_year_id: query.academic_year_id,
        semester_id: query.semester_id,
        status: query.status,
        overdue_only: query.overdue_only.unwrap_or(false),
        today_wib: today_jakarta(&state.tz),
        is_opening_balance: query.is_opening_balance,
        period_year: query.period_year,
        period_month: query.period_month,
        grade_payer_ids,
        search_pattern,
    };

    let (rows, total) = reader::find_paginated(&state.pool, &filter).await?;
    let items = rows.into_iter().map(StudentBillDto::from).collect();
    Ok(PaginatedResponse::new(
        items,
        total,
        pagination.page,
        pagination.limit,
    ))
}
