use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::accounts::domain::{AccountSystemPatch, assert_account_mutable_on_system};
use crate::modules::accounts::dto::AccountDto;
use crate::modules::accounts::repo;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    is_active: bool,
) -> Result<AccountDto, AppError> {
    let Some(existing) = repo::find_account_by_id_tx(&state.pool, id).await? else {
        return Err(AppError::not_found("Akun tidak ditemukan"));
    };
    assert_account_mutable_on_system(
        &existing,
        &AccountSystemPatch {
            is_active: Some(is_active),
            ..AccountSystemPatch::default()
        },
    )?;
    let updated = repo::set_status(&state.pool, id, is_active).await?;
    Ok(AccountDto::from(updated))
}
