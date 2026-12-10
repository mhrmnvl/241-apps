use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::dto::{FundDto, ListFundsQuery};
use crate::modules::funds::repo::fund_repo;
use crate::modules::ledger::read_balances_snapshot;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    query: ListFundsQuery,
) -> Result<Vec<FundDto>, AppError> {
    let rows =
        fund_repo::find_all(&state.pool, query.is_active, query.kind, query.restriction).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let snapshot = read_balances_snapshot(&state.pool, &[], &ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let balance = snapshot
                .fund_cash_balances
                .get(&row.id)
                .copied()
                .unwrap_or(0);
            FundDto::from_row(row, balance)
        })
        .collect())
}
