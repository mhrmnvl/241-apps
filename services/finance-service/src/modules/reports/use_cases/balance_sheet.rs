use chrono::NaiveDate;
use platform_core::error::AppError;

use crate::modules::reports::domain::{
    BalanceSheetReport, build_balance_sheet_report, resolve_as_of_date,
};
use crate::modules::reports::repo::isak35_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetBalanceSheetInput {
    pub as_of_date: Option<NaiveDate>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetBalanceSheetInput,
) -> Result<BalanceSheetReport, AppError> {
    let as_of_date = resolve_as_of_date(input.as_of_date, state.tz);
    let aggregates = isak35_reader::read_balance_sheet(&state.pool, as_of_date).await?;
    Ok(build_balance_sheet_report(as_of_date, &aggregates))
}
