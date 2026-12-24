use jiff::civil::Date;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::find_fund_by_id_tx;
use crate::modules::reports::domain::{CashFlowReport, build_cash_flow_report, resolve_date_range};
use crate::modules::reports::repo::cash_flow_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetCashFlowInput {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetCashFlowInput,
) -> Result<CashFlowReport, AppError> {
    let (date_from, date_to) = resolve_date_range(input.date_from, input.date_to, &state.tz)?;
    let fund = match input.fund_id {
        Some(id) => Some(
            find_fund_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("FUND_NOT_FOUND"))?,
        ),
        None => None,
    };

    let (opening_cash, rows) = cash_flow_reader::read_cash_flow(
        &state.pool,
        date_from,
        date_to,
        fund.as_ref().map(|f| f.id),
    )
    .await?;

    Ok(build_cash_flow_report(
        date_from,
        date_to,
        fund.map(|f| f.id),
        opening_cash,
        &rows,
    ))
}
