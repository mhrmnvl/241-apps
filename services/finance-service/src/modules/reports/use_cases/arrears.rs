use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::payer_directory::resolve_for_bills;
use crate::modules::bills::domain::normalize_search_pattern;
use crate::modules::reports::domain::{ArrearsReport, build_arrears_report, resolve_as_of_date};
use crate::modules::reports::repo::stage2_bills_reader::{UnpaidBillsFilter, read_unpaid_bills};
use crate::platform::student_lookup::StudentStatusFilter;
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetArrearsInput {
    pub as_of_date: Option<NaiveDate>,
    pub payer_kind: Option<PayerKind>,
    pub student_status: Option<StudentStatusFilter>,
    pub fund_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub overdue_only: bool,
    pub search: Option<String>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetArrearsInput,
) -> Result<ArrearsReport, AppError> {
    let as_of_date = resolve_as_of_date(input.as_of_date, state.tz);
    let search_pattern = normalize_search_pattern(input.search.as_deref())?;
    let bills = read_unpaid_bills(
        &state.pool,
        &UnpaidBillsFilter {
            payer_kind: input.payer_kind,
            fund_id: input.fund_id,
            academic_year_id: input.academic_year_id,
            semester_id: input.semester_id,
            overdue_only: input.overdue_only,
            as_of_date,
            search_pattern,
        },
    )
    .await?;

    let directory = resolve_for_bills(state, &bills, input.student_status).await;
    Ok(build_arrears_report(
        as_of_date,
        &bills,
        &directory,
        input.fund_id,
        input.overdue_only,
        input.student_status,
    ))
}
