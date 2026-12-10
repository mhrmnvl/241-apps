use platform_core::error::AppError;

use crate::modules::accounts::domain::{
    assert_parent_compatible, default_normal_balance_for, validate_code, validate_name,
};
use crate::modules::accounts::dto::{AccountDto, CreateAccountRequest};
use crate::modules::accounts::repo::{self, CreateAccountRepoInput};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    input: CreateAccountRequest,
) -> Result<AccountDto, AppError> {
    let code = validate_code(&input.code)?;
    let name = validate_name(&input.name)?;

    if repo::find_account_by_code_tx(&state.pool, &code)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode akun {code} sudah terdaftar"),
        });
    }

    if let Some(parent_id) = input.parent_id {
        let Some(parent) = repo::find_account_by_id_tx(&state.pool, parent_id).await? else {
            return Err(AppError::not_found("Akun induk tidak ditemukan"));
        };
        assert_parent_compatible(&parent, input.account_type)?;
    }

    let created = repo::create(
        &state.pool,
        &CreateAccountRepoInput {
            code,
            name,
            account_type: input.account_type,
            normal_balance: input
                .normal_balance
                .unwrap_or_else(|| default_normal_balance_for(input.account_type)),
            restriction: input.restriction,
            parent_id: input.parent_id,
            is_posting: input.is_posting.unwrap_or(true),
            is_active: input.is_active.unwrap_or(true),
        },
    )
    .await?;
    Ok(AccountDto::from(created))
}
