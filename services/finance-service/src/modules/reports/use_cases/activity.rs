use jiff::civil::Date;
use platform_core::error::AppError;

use crate::modules::reports::domain::{ActivityReport, build_activity_report, resolve_date_range};
use crate::modules::reports::repo::isak35_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetActivityInput {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetActivityInput,
) -> Result<ActivityReport, AppError> {
    let (date_from, date_to) = resolve_date_range(input.date_from, input.date_to, &state.tz)?;
    let (beginning_unrestricted, beginning_restricted, aggregates) =
        isak35_reader::read_activity(&state.pool, date_from, date_to).await?;
    Ok(build_activity_report(
        date_from,
        date_to,
        beginning_unrestricted,
        beginning_restricted,
        &aggregates,
    ))
}
