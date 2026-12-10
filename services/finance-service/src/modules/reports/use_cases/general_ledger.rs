use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::accounts::find_account_by_id_tx;
use crate::modules::funds::find_fund_by_id_tx;
use crate::modules::reports::domain::{
    GeneralLedgerReport, RawGeneralLedgerAccountInput, build_general_ledger_report,
    resolve_date_range,
};
use crate::modules::reports::repo::gl_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetGeneralLedgerInput {
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetGeneralLedgerInput,
) -> Result<GeneralLedgerReport, AppError> {
    let (from_date, to_date) = resolve_date_range(input.from_date, input.to_date, state.tz)?;
    let account = match input.account_id {
        Some(id) => Some(
            find_account_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("Akun COA tidak ditemukan"))?,
        ),
        None => None,
    };
    let fund = match input.fund_id {
        Some(id) => Some(
            find_fund_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("Dana tidak ditemukan"))?,
        ),
        None => None,
    };

    let mut raw_accounts = gl_reader::read_general_ledger(
        &state.pool,
        from_date,
        to_date,
        account.as_ref().map(|a| a.id),
        fund.as_ref().map(|f| f.id),
    )
    .await?;

    if let Some(ref acc) = account
        && raw_accounts.is_empty()
    {
        raw_accounts.push(RawGeneralLedgerAccountInput {
            account_id: acc.id,
            account_code: acc.code.clone(),
            account_name: acc.name.clone(),
            account_type: acc.account_type,
            normal_balance: acc.normal_balance,
            opening_debit: 0,
            opening_credit: 0,
            lines: Vec::new(),
        });
    }

    Ok(build_general_ledger_report(
        from_date,
        to_date,
        account.map(|a| a.id),
        fund.map(|f| f.id),
        raw_accounts,
    ))
}
