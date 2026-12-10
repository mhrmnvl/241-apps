use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::find_fund_by_id_tx;
use crate::modules::reports::domain::{
    TrialBalanceReport, build_trial_balance_report, resolve_as_of_date,
};
use crate::modules::reports::repo::tb_reader;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetTrialBalanceInput {
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub as_of_date: Option<NaiveDate>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetTrialBalanceInput,
) -> Result<TrialBalanceReport, AppError> {
    if let (Some(as_of), Some(to)) = (input.as_of_date, input.to_date)
        && as_of != to
    {
        return Err(AppError::bad_request(
            "asOfDate dan toDate tidak boleh berbeda jika keduanya diisi",
        ));
    }
    let as_of_date = resolve_as_of_date(input.as_of_date.or(input.to_date), state.tz);
    if let Some(from) = input.from_date
        && from > as_of_date
    {
        return Err(AppError::bad_request(
            "fromDate tidak boleh setelah asOfDate",
        ));
    }

    let fund = match input.fund_id {
        Some(id) => Some(
            find_fund_by_id_tx(&state.pool, id)
                .await?
                .ok_or_else(|| AppError::not_found("Dana tidak ditemukan"))?,
        ),
        None => None,
    };

    let rows = tb_reader::read_trial_balance(
        &state.pool,
        input.from_date,
        as_of_date,
        fund.as_ref().map(|f| f.id),
    )
    .await?;

    Ok(build_trial_balance_report(
        input.from_date,
        as_of_date,
        fund.map(|f| f.id),
        rows,
    ))
}
