use jiff::civil::Date;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::cash_accounts::find_cash_account_by_id_tx;
use crate::modules::funds::find_fund_by_id_tx;
use crate::modules::reports::domain::{CashbookReport, build_cashbook_report, resolve_date_range};
use crate::modules::reports::repo::cashbook_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetCashbookInput {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetCashbookInput,
) -> Result<CashbookReport, AppError> {
    let (date_from, date_to) = resolve_date_range(input.date_from, input.date_to, &state.tz)?;
    let cash_account = match input.cash_account_id {
        Some(id) => Some(
            find_cash_account_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("CASH_ACCOUNT_NOT_FOUND"))?,
        ),
        None => None,
    };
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
        cash_account.as_ref().map(|c| c.coa_account_id),
        fund.as_ref().map(|f| f.id),
    )
    .await?;

    Ok(build_cashbook_report(
        date_from,
        date_to,
        cash_account.map(|c| c.id),
        fund.map(|f| f.id),
        opening_balance,
        lines,
    ))
}
