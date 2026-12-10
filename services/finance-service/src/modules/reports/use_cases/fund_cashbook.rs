use chrono::NaiveDate;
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
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetFundCashbookInput,
) -> Result<FundCashbookReport, AppError> {
    let (from_date, to_date) = resolve_date_range(input.from_date, input.to_date, state.tz)?;
    let fund = match input.fund_id {
        Some(id) => Some(
            find_fund_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("Dana tidak ditemukan"))?,
        ),
        None => None,
    };

    let (opening_balance, lines) = cashbook_reader::read_cashbook(
        &state.pool,
        from_date,
        to_date,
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
        from_date,
        to_date,
        header,
        opening_balance,
        lines,
    ))
}
