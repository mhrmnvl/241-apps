use platform_core::error::AppError;

use crate::modules::cash_accounts::list_active_bank_accounts;
use crate::modules::transfer_confirmations::domain::sort_bank_accounts;
use crate::modules::transfer_confirmations::dto::MeBankAccountDto;
use crate::state::FinanceState;

pub(in crate::modules::transfer_confirmations) async fn execute(
    state: &FinanceState,
) -> Result<Vec<MeBankAccountDto>, AppError> {
    let mut accounts = list_active_bank_accounts(&state.pool).await?;
    sort_bank_accounts(&mut accounts);
    Ok(accounts.into_iter().map(MeBankAccountDto::from).collect())
}
