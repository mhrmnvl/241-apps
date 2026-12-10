use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::cash_accounts::dto::{CashAccountDto, ListCashAccountsQuery};
use crate::modules::cash_accounts::repo;
use crate::modules::ledger::read_balances_snapshot;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    query: ListCashAccountsQuery,
) -> Result<Vec<CashAccountDto>, AppError> {
    let rows = repo::find_all(&state.pool, query.account_type, query.is_active).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let snapshot = read_balances_snapshot(&state.pool, &ids, &[]).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let balance = snapshot
                .cash_account_balances
                .get(&row.id)
                .copied()
                .unwrap_or(0);
            CashAccountDto::from_row(row, balance)
        })
        .collect())
}
