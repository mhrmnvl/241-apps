use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::cash_accounts::domain::{
    CASH_DEFAULT_LOCK_KEY, CashAccountRow, MAX_ACCOUNT_HOLDER_LEN, MAX_ACCOUNT_NUMBER_LEN,
    MAX_BANK_NAME_LEN, apply_optional_text_patch, validate_code, validate_name,
};
use crate::modules::cash_accounts::dto::{CashAccountDto, UpdateCashAccountRequest};
use crate::modules::cash_accounts::repo::{self, UpdateCashAccountRepoInput};
use crate::modules::ledger::{acquire_advisory_locks_tx, read_balances_snapshot};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    input: UpdateCashAccountRequest,
) -> Result<CashAccountDto, AppError> {
    let Some(existing) = repo::find_cash_account_by_id_tx(&state.pool, id).await? else {
        return Err(AppError::not_found("Akun kas tidak ditemukan"));
    };
    let current_code = existing.code.clone();
    let set_default = input.is_default == Some(true);
    let repo_input = build_update_input(existing, input)?;

    if repo_input.code != current_code
        && repo::find_by_code_tx(&state.pool, &repo_input.code)
            .await?
            .is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode akun kas {} sudah terdaftar", repo_input.code),
        });
    }

    let mut tx = state.pool.begin().await?;
    if set_default {
        acquire_advisory_locks_tx(&mut tx, &[CASH_DEFAULT_LOCK_KEY.to_owned()]).await?;
        repo::clear_default_tx(&mut tx, Some(id)).await?;
    }
    let updated = repo::update_tx(&mut tx, id, &repo_input).await?;
    tx.commit().await?;

    let balance = read_balances_snapshot(&state.pool, &[updated.id], &[])
        .await?
        .cash_account_balances
        .get(&updated.id)
        .copied()
        .unwrap_or(0);
    Ok(CashAccountDto::from_row(updated, balance))
}

fn build_update_input(
    existing: CashAccountRow,
    input: UpdateCashAccountRequest,
) -> Result<UpdateCashAccountRepoInput, AppError> {
    let code = input.code.as_deref().map(validate_code).transpose()?;
    let name = input.name.as_deref().map(validate_name).transpose()?;
    let bank_name = apply_optional_text_patch(
        existing.bank_name,
        input.bank_name,
        "Nama bank",
        MAX_BANK_NAME_LEN,
    )?;
    let account_number = apply_optional_text_patch(
        existing.account_number,
        input.account_number,
        "Nomor rekening",
        MAX_ACCOUNT_NUMBER_LEN,
    )?;
    let account_holder = apply_optional_text_patch(
        existing.account_holder,
        input.account_holder,
        "Nama pemilik rekening",
        MAX_ACCOUNT_HOLDER_LEN,
    )?;
    Ok(UpdateCashAccountRepoInput {
        code: code.unwrap_or(existing.code),
        name: name.unwrap_or(existing.name),
        account_type: input.account_type.unwrap_or(existing.account_type),
        bank_name,
        account_number,
        account_holder,
        is_default: input.is_default.unwrap_or(existing.is_default),
        is_active: input.is_active.unwrap_or(existing.is_active),
    })
}
