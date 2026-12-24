use platform_core::error::AppError;
use uuid::Uuid;

use super::enrich_cashier_deposit;
use crate::modules::cashier_deposits::dto::{CashierDepositDetailDto, CashierDepositDto};
use crate::modules::cashier_deposits::repo::reader;
use crate::state::FinanceState;

pub(in crate::modules::cashier_deposits) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<CashierDepositDetailDto, AppError> {
    let deposit = reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("DEPOSIT_NOT_FOUND"))?;
    let resolved = enrich_cashier_deposit(state, deposit).await?;
    let school = state.identity_lookup.get_school_profile().await?;

    Ok(CashierDepositDetailDto {
        school,
        deposit: CashierDepositDto::from(resolved),
    })
}
