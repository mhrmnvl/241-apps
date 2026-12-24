use jiff::civil::Date;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::find_fund_by_id_tx;
use crate::modules::reports::domain::{
    FundCashbookHeader, FundCashbookReport, build_fund_cashbook_report, resolve_date_range,
};
use crate::modules::reports::repo::cashbook_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetFundCashbookInput {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetFundCashbookInput,
) -> Result<FundCashbookReport, AppError> {
    let (date_from, date_to) = resolve_date_range(input.date_from, input.date_to, &state.tz)?;
    let fund = match input.fund_id {
        Some(id) => Some(
            find_fund_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("FUND_NOT_FOUND"))?,
        ),
        None => None,
    };

    let (opening_balance, lines) = cashbook_reader::read_cashbook(
        &state.pool,
        date_from,
        date_to,
        None,
        fund.as_ref().map(|f| f.id),
    )
    .await?;

    let header = fund.map(|f| FundCashbookHeader {
        id: f.id,
        code: f.code,
        name: f.name,
        restriction: f.restriction,
        kind: f.kind,
    });
    Ok(build_fund_cashbook_report(
        date_from,
        date_to,
        header,
        opening_balance,
        lines,
    ))
}
