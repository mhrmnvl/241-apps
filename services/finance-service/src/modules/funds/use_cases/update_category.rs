use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::find_account_by_id_tx;
use crate::modules::funds::domain::{
    MAX_CATEGORY_CODE_LEN, MAX_CATEGORY_NAME_LEN, assert_category_coa_alignment,
    validate_required_text,
};
use crate::modules::funds::dto::{TransactionCategoryDto, UpdateCategoryRequest};
use crate::modules::funds::repo::{CategoryWriteInput, category_repo, fund_repo};
use crate::shared::enums::CategoryDirection;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    fund_id: Uuid,
    category_id: Uuid,
    input: UpdateCategoryRequest,
) -> Result<TransactionCategoryDto, AppError> {
    let Some(fund) = fund_repo::find_fund_by_id_tx(&state.pool, fund_id).await? else {
        return Err(AppError::not_found("Dana tidak ditemukan"));
    };
    let Some(existing) =
        category_repo::find_by_id_in_fund(&state.pool, category_id, fund_id).await?
    else {
        return Err(AppError::not_found("Kategori transaksi tidak ditemukan"));
    };
    let (code, name) = validate_text_fields(&input)?;
    let direction = input.direction.unwrap_or(existing.direction);
    let coa_id = input.coa_account_id.unwrap_or(existing.coa_account_id);
    let require_active = input.coa_account_id.is_some() || input.is_active == Some(true);

    validate_category_coa(&state.pool, coa_id, direction, require_active).await?;
    assert_code_available(
        &state.pool,
        fund_id,
        &fund.code,
        &existing.code,
        code.as_deref(),
    )
    .await?;

    let updated = category_repo::update(
        &state.pool,
        existing.id,
        &CategoryWriteInput {
            fund_id,
            code: code.unwrap_or(existing.code),
            name: name.unwrap_or(existing.name),
            direction,
            scope: input.scope.unwrap_or(existing.scope),
            coa_account_id: coa_id,
            is_active: input.is_active.unwrap_or(existing.is_active),
        },
    )
    .await?;
    Ok(TransactionCategoryDto::from(updated))
}

fn validate_text_fields(
    input: &UpdateCategoryRequest,
) -> Result<(Option<String>, Option<String>), AppError> {
    let code = input
        .code
        .as_deref()
        .map(|raw| validate_required_text(raw, "Kode kategori", MAX_CATEGORY_CODE_LEN))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|raw| validate_required_text(raw, "Nama kategori", MAX_CATEGORY_NAME_LEN))
        .transpose()?;
    Ok((code, name))
}

async fn assert_code_available(
    pool: &PgPool,
    fund_id: Uuid,
    fund_code: &str,
    current_code: &str,
    next_code: Option<&str>,
) -> Result<(), AppError> {
    let Some(code) = next_code.filter(|c| *c != current_code) else {
        return Ok(());
    };
    if category_repo::find_by_code_in_fund(pool, fund_id, code)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode kategori {code} sudah terdaftar pada dana {fund_code}"),
        });
    }
    Ok(())
}

async fn validate_category_coa(
    pool: &PgPool,
    coa_account_id: Uuid,
    direction: CategoryDirection,
    require_active: bool,
) -> Result<(), AppError> {
    let Some(coa) = find_account_by_id_tx(pool, coa_account_id).await? else {
        return Err(AppError::not_found("Akun COA tidak ditemukan"));
    };
    if !coa.is_posting {
        return Err(AppError::bad_request(
            "Akun COA kategori harus berupa akun posting",
        ));
    }
    if require_active && !coa.is_active {
        return Err(AppError::bad_request(
            "Akun COA kategori harus berupa akun posting aktif",
        ));
    }
    assert_category_coa_alignment(direction, coa.account_type)
}
