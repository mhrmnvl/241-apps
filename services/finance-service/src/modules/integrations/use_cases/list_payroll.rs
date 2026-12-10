use std::collections::HashMap;

use platform_core::error::AppError;

use crate::modules::integrations::domain::payroll::{
    build_payroll_run_queue, payroll_source_ref, validate_payroll_year_filter,
};
use crate::modules::integrations::dto::{ListPayrollRunsQuery, PayrollRunIntegrationItemDto};
use crate::modules::integrations::repo::find_posted_by_source_refs;
use crate::platform::payroll_runs::{PayrollRunRef, PayrollRunStatus, PayrollRunsQuery};
use crate::shared::enums::JournalSourceType;
use crate::state::FinanceState;

pub(in crate::modules::integrations) async fn execute(
    state: &FinanceState,
    query: ListPayrollRunsQuery,
) -> Result<Vec<PayrollRunIntegrationItemDto>, AppError> {
    let year = validate_payroll_year_filter(query.year)?;
    let runs = state
        .payroll_runs
        .list_runs(&PayrollRunsQuery {
            year,
            status: Some(PayrollRunStatus::Approved),
        })
        .await?;
    let approved_runs: Vec<PayrollRunRef> = runs
        .into_iter()
        .filter(|run| {
            run.status == PayrollRunStatus::Approved && year.is_none_or(|y| run.year == y)
        })
        .collect();

    let source_refs: Vec<String> = approved_runs
        .iter()
        .map(|run| payroll_source_ref(run.id))
        .collect();
    let posted_entries =
        find_posted_by_source_refs(&state.pool, JournalSourceType::PayrollImport, &source_refs)
            .await?;
    let posted_by_ref: HashMap<_, _> = posted_entries
        .into_iter()
        .map(|entry| (entry.source_ref.clone(), entry))
        .collect();

    Ok(build_payroll_run_queue(&approved_runs, &posted_by_ref)?
        .into_iter()
        .map(PayrollRunIntegrationItemDto::from)
        .collect())
}
