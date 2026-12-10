use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::domain::{
    AccountRow, AccountSystemPatch, apply_patch_field, assert_account_mutable_on_system,
    assert_parent_compatible, assert_usage_allows_update, validate_code, validate_name,
};
use crate::modules::accounts::dto::{AccountDto, UpdateAccountRequest};
use crate::modules::accounts::repo::{self, UpdateAccountRepoInput};
use crate::shared::enums::AccountType;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    id: Uuid,
    input: UpdateAccountRequest,
) -> Result<AccountDto, AppError> {
    let Some(existing) = repo::find_account_by_id_tx(&state.pool, id).await? else {
        return Err(AppError::not_found("Akun tidak ditemukan"));
    };
    let code = input.code.as_deref().map(validate_code).transpose()?;
    let name = input.name.as_deref().map(validate_name).transpose()?;
    assert_system_patch(&existing, code.as_deref(), &input)?;
    assert_code_available(&state.pool, &existing.code, code.as_deref()).await?;

    let next_type = input.account_type.unwrap_or(existing.account_type);
    let next_parent = apply_patch_field(existing.parent_id, &input.parent_id);
    validate_hierarchy_and_usage(
        &state.pool,
        &existing,
        next_type,
        next_parent,
        input.is_posting,
    )
    .await?;

    let repo_input = UpdateAccountRepoInput {
        code: code.unwrap_or(existing.code),
        name: name.unwrap_or(existing.name),
        account_type: next_type,
        normal_balance: input.normal_balance.unwrap_or(existing.normal_balance),
        restriction: apply_patch_field(existing.restriction, &input.restriction),
        parent_id: next_parent,
        is_posting: input.is_posting.unwrap_or(existing.is_posting),
        is_active: input.is_active.unwrap_or(existing.is_active),
    };
    let updated = repo::update(&state.pool, id, &repo_input).await?;
    Ok(AccountDto::from(updated))
}

fn assert_system_patch(
    existing: &AccountRow,
    code: Option<&str>,
    input: &UpdateAccountRequest,
) -> Result<(), AppError> {
    assert_account_mutable_on_system(
        existing,
        &AccountSystemPatch {
            code,
            account_type: input.account_type,
            normal_balance: input.normal_balance,
            restriction: input.restriction.clone(),
            parent_id: input.parent_id.clone(),
            is_posting: input.is_posting,
            is_active: input.is_active,
        },
    )
}

async fn assert_code_available(
    pool: &PgPool,
    current_code: &str,
    next_code: Option<&str>,
) -> Result<(), AppError> {
    let Some(code) = next_code.filter(|c| *c != current_code) else {
        return Ok(());
    };
    if repo::find_account_by_code_tx(pool, code).await?.is_some() {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode akun {code} sudah terdaftar"),
        });
    }
    Ok(())
}

async fn validate_hierarchy_and_usage(
    pool: &PgPool,
    existing: &AccountRow,
    effective_type: AccountType,
    next_parent: Option<Uuid>,
    new_is_posting: Option<bool>,
) -> Result<(), AppError> {
    let parent_changed = next_parent != existing.parent_id;
    let type_changed = effective_type != existing.account_type;
    let posting_changed = new_is_posting.is_some_and(|v| v != existing.is_posting);

    if parent_changed {
        validate_new_parent(pool, existing.id, next_parent, effective_type).await?;
    } else if type_changed
        && let Some(parent_id) = existing.parent_id
        && let Some(parent) = repo::find_account_by_id_tx(pool, parent_id).await?
        && parent.account_type != effective_type
    {
        return Err(AppError::bad_request(
            "Tipe akun anak harus sama dengan tipe akun induk",
        ));
    }

    if type_changed || posting_changed {
        let usage = repo::get_usage(pool, existing.id).await?;
        assert_usage_allows_update(type_changed, posting_changed, new_is_posting, &usage)?;
    }
    Ok(())
}

async fn validate_new_parent(
    pool: &PgPool,
    account_id: Uuid,
    next_parent: Option<Uuid>,
    effective_type: AccountType,
) -> Result<(), AppError> {
    let Some(parent_id) = next_parent else {
        return Ok(());
    };
    if parent_id == account_id {
        return Err(AppError::bad_request(
            "Akun tidak boleh menjadi induk bagi dirinya sendiri",
        ));
    }
    let Some(parent) = repo::find_account_by_id_tx(pool, parent_id).await? else {
        return Err(AppError::not_found("Akun induk tidak ditemukan"));
    };
    assert_parent_compatible(&parent, effective_type)?;
    if repo::would_create_cycle(pool, account_id, parent_id).await? {
        return Err(AppError::bad_request(
            "Hierarki induk melingkar tidak diperbolehkan",
        ));
    }
    Ok(())
}
