use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::fiscal_periods::domain::validate_period;
use crate::modules::fiscal_periods::dto::FiscalPeriodDto;
use crate::modules::fiscal_periods::repo;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    year: i32,
    month: i32,
    actor_id: Uuid,
) -> Result<FiscalPeriodDto, AppError> {
    validate_period(year, month)?;
    let closed = repo::close(&state.pool, year, month, actor_id).await?;
    Ok(FiscalPeriodDto::from(closed))
}
