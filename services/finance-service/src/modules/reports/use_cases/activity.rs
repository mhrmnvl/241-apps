use chrono::NaiveDate;
use platform_core::error::AppError;

use crate::modules::reports::domain::{ActivityReport, build_activity_report, resolve_date_range};
use crate::modules::reports::repo::isak35_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetActivityInput {
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetActivityInput,
) -> Result<ActivityReport, AppError> {
    let (from_date, to_date) = resolve_date_range(input.from_date, input.to_date, state.tz)?;
    let (beginning_unrestricted, beginning_restricted, aggregates) =
        isak35_reader::read_activity(&state.pool, from_date, to_date).await?;
    Ok(build_activity_report(
        from_date,
        to_date,
        beginning_unrestricted,
        beginning_restricted,
        &aggregates,
    ))
}
