use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::accounts::{allocate_cash_posting_coa_tx, find_account_by_id_tx};
use crate::modules::cash_accounts::domain::{
    CASH_DEFAULT_LOCK_KEY, MAX_ACCOUNT_HOLDER_LEN, MAX_ACCOUNT_NUMBER_LEN, MAX_BANK_NAME_LEN,
    assert_bindable_cash_coa, validate_code, validate_name, validate_optional_text,
};
use crate::modules::cash_accounts::dto::{CashAccountDto, CreateCashAccountRequest};
use crate::modules::cash_accounts::repo::{self, CreateCashAccountRepoInput};
use crate::modules::ledger::{acquire_advisory_locks_tx, read_balances_snapshot};
use crate::state::FinanceState;

struct ValidatedCreate {
    code: String,
    name: String,
    bank_name: Option<String>,
    account_number: Option<String>,
    account_holder: Option<String>,
    is_default: bool,
    is_active: bool,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: CreateCashAccountRequest,
) -> Result<CashAccountDto, AppError> {
    let valid = validate_create(&input)?;
    let mut tx = state.pool.begin().await?;
    if valid.is_default {
        acquire_advisory_locks_tx(&mut tx, &[CASH_DEFAULT_LOCK_KEY.to_owned()]).await?;
    }
    if repo::find_by_code_tx(&mut *tx, &valid.code)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode akun kas {} sudah terdaftar", valid.code),
        });
    }
    let coa_account_id = resolve_coa_account_tx(&mut tx, input.coa_account_id, &valid.name).await?;
    if valid.is_default {
        repo::clear_default_tx(&mut tx, None).await?;
    }
    let created = repo::create_tx(
        &mut tx,
        &CreateCashAccountRepoInput {
            code: valid.code,
            name: valid.name,
            account_type: input.account_type,
            bank_name: valid.bank_name,
            account_number: valid.account_number,
            account_holder: valid.account_holder,
            coa_account_id,
            is_default: valid.is_default,
            is_active: valid.is_active,
        },
    )
    .await?;
    tx.commit().await?;

    let balance = read_initial_balance(state, created.id, input.coa_account_id.is_some()).await?;
    Ok(CashAccountDto::from_row(created, balance))
}

fn validate_create(input: &CreateCashAccountRequest) -> Result<ValidatedCreate, AppError> {
    Ok(ValidatedCreate {
        code: validate_code(&input.code)?,
        name: validate_name(&input.name)?,
        bank_name: validate_optional_text(
            input.bank_name.as_deref(),
            "Nama bank",
            MAX_BANK_NAME_LEN,
        )?,
        account_number: validate_optional_text(
            input.account_number.as_deref(),
            "Nomor rekening",
            MAX_ACCOUNT_NUMBER_LEN,
        )?,
        account_holder: validate_optional_text(
            input.account_holder.as_deref(),
            "Nama pemilik rekening",
            MAX_ACCOUNT_HOLDER_LEN,
        )?,
        is_default: input.is_default.unwrap_or(false),
        is_active: input.is_active.unwrap_or(true),
    })
}

async fn read_initial_balance(
    state: &FinanceState,
    cash_account_id: Uuid,
    bound_existing_coa: bool,
) -> Result<i64, AppError> {
    if !bound_existing_coa {
        return Ok(0);
    }
    let snap = read_balances_snapshot(&state.pool, &[cash_account_id], &[]).await?;
    Ok(snap
        .cash_account_balances
        .get(&cash_account_id)
        .copied()
        .unwrap_or(0))
}

async fn resolve_coa_account_tx(
    tx: &mut Transaction<'_, Postgres>,
    requested_coa_id: Option<Uuid>,
    name: &str,
) -> Result<Uuid, AppError> {
    let Some(coa_id) = requested_coa_id else {
        let allocated = allocate_cash_posting_coa_tx(tx, name).await?;
        return Ok(allocated.id);
    };
    let Some(coa) = find_account_by_id_tx(&mut **tx, coa_id).await? else {
        return Err(AppError::not_found("Akun COA tidak ditemukan"));
    };
    assert_bindable_cash_coa(&coa)?;
    if repo::find_by_coa_account_id_tx(&mut **tx, coa.id)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Akun COA {} sudah terhubung ke akun kas lain", coa.code),
        });
    }
    Ok(coa.id)
}
