use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::find_fund_by_id_tx;
use crate::modules::reports::domain::{CashFlowReport, build_cash_flow_report, resolve_date_range};
use crate::modules::reports::repo::cash_flow_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetCashFlowInput {
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetCashFlowInput,
) -> Result<CashFlowReport, AppError> {
    let (from_date, to_date) = resolve_date_range(input.from_date, input.to_date, state.tz)?;
    let fund = match input.fund_id {
        Some(id) => Some(
            find_fund_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("Dana tidak ditemukan"))?,
        ),
        None => None,
    };

    let (opening_cash, rows) = cash_flow_reader::read_cash_flow(
        &state.pool,
        from_date,
        to_date,
        fund.as_ref().map(|f| f.id),
    )
    .await?;

    Ok(build_cash_flow_report(
        from_date,
        to_date,
        fund.map(|f| f.id),
        opening_cash,
        &rows,
    ))
}
