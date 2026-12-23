use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::accounts::find_account_by_id_tx;
use crate::modules::funds::dto::TransactionCategoryDto;
use crate::modules::funds::repo::{category_repo, fund_repo};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    fund_id: Uuid,
    category_id: Uuid,
    is_active: bool,
) -> Result<TransactionCategoryDto, AppError> {
    if fund_repo::find_fund_by_id_tx(&state.pool, fund_id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("FUND_NOT_FOUND"));
    }
    let Some(existing) =
        category_repo::find_by_id_in_fund(&state.pool, category_id, fund_id).await?
    else {
        return Err(AppError::not_found("CATEGORY_NOT_FOUND"));
    };
    if is_active {
        let coa = find_account_by_id_tx(&state.pool, existing.coa_account_id).await?;
        if coa.is_none_or(|account| !account.is_active) {
            return Err(AppError::bad_request("CATEGORY_ACCOUNT_INACTIVE"));
        }
    }
    let updated = category_repo::set_status(&state.pool, existing.id, is_active).await?;
    Ok(TransactionCategoryDto::from(updated))
}
