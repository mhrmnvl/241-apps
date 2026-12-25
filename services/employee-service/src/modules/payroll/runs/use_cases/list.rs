use platform_core::error::AppError;
use uuid::Uuid;

use super::enrich_runs;
use crate::modules::payroll::runs::http::dto::{PayrollRunDto, PayrollRunQuery};
use crate::modules::payroll::runs::repo;
use crate::state::EmployeeState;

pub(crate) async fn list(
    state: &EmployeeState,
    query: PayrollRunQuery,
) -> Result<Vec<PayrollRunDto>, AppError> {
    let records = repo::list_runs(&state.pool, query.year, query.status).await?;
    enrich_runs(state, records).await
}

pub(crate) async fn detail(state: &EmployeeState, id: Uuid) -> Result<PayrollRunDto, AppError> {
    let record = repo::find_run_with_totals(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("PAYROLL_NOT_FOUND"))?;
    super::enrich_one_run(state, record).await
}
