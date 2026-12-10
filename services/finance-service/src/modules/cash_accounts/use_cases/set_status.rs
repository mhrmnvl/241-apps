use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::cash_accounts::dto::CashAccountDto;
use crate::modules::cash_accounts::repo;
use crate::modules::ledger::read_balances_snapshot;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    is_active: bool,
) -> Result<CashAccountDto, AppError> {
    if repo::find_cash_account_by_id_tx(&state.pool, id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("Akun kas tidak ditemukan"));
    }
    let updated = repo::set_status(&state.pool, id, is_active).await?;
    let balance = read_balances_snapshot(&state.pool, &[updated.id], &[])
        .await?
        .cash_account_balances
        .get(&updated.id)
        .copied()
        .unwrap_or(0);
    Ok(CashAccountDto::from_row(updated, balance))
}
