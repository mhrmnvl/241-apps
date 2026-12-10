use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::domain::{FundSystemPatch, assert_fund_mutable_on_system};
use crate::modules::funds::dto::FundDto;
use crate::modules::funds::repo::fund_repo;
use crate::modules::ledger::read_balances_snapshot;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    is_active: bool,
) -> Result<FundDto, AppError> {
    let Some(existing) = fund_repo::find_fund_by_id_tx(&state.pool, id).await? else {
        return Err(AppError::not_found("Dana tidak ditemukan"));
    };
    assert_fund_mutable_on_system(
        &existing,
        &FundSystemPatch {
            is_active: Some(is_active),
            ..FundSystemPatch::default()
        },
    )?;
    let updated = fund_repo::set_status(&state.pool, id, is_active).await?;
    let balance = read_balances_snapshot(&state.pool, &[], &[updated.id])
        .await?
        .fund_cash_balances
        .get(&updated.id)
        .copied()
        .unwrap_or(0);
    Ok(FundDto::from_row(updated, balance))
}
