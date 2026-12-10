use platform_core::error::AppError;

use crate::modules::fiscal_periods::domain::validate_year_filter;
use crate::modules::fiscal_periods::dto::FiscalPeriodDto;
use crate::modules::fiscal_periods::repo;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    year: Option<i32>,
) -> Result<Vec<FiscalPeriodDto>, AppError> {
    let valid_year = validate_year_filter(year)?;
    let rows = repo::find_all(&state.pool, valid_year).await?;
    Ok(rows.into_iter().map(FiscalPeriodDto::from).collect())
}
