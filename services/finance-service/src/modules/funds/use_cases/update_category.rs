use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::find_account_by_id_tx;
use crate::modules::funds::domain::{
    MAX_CATEGORY_CODE_LEN, MAX_CATEGORY_NAME_LEN, assert_category_coa_alignment,
    validate_required_text,
};
use crate::modules::funds::dto::{TransactionCategoryDto, UpdateCategoryRequest};
use crate::modules::funds::repo::{CategoryUpdateInput, category_repo, fund_repo};
use crate::shared::enums::CategoryDirection;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    fund_id: Uuid,
    category_id: Uuid,
    input: UpdateCategoryRequest,
) -> Result<TransactionCategoryDto, AppError> {
    let Some(fund) = fund_repo::find_fund_by_id_tx(&state.pool, fund_id).await? else {
        return Err(AppError::not_found("FUND_NOT_FOUND"));
    };
    let Some(existing) =
        category_repo::find_by_id_in_fund(&state.pool, category_id, fund_id).await?
    else {
        return Err(AppError::not_found("CATEGORY_NOT_FOUND"));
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
        &CategoryUpdateInput {
            code: code.unwrap_or(existing.code),
            name: name.unwrap_or(existing.name),
            direction,
            scope: input.scope.unwrap_or(existing.scope),
            coa_account_id: coa_id,
            is_active: input.is_active,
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
        .map(|raw| validate_required_text(raw, "categoryCode", MAX_CATEGORY_CODE_LEN))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|raw| validate_required_text(raw, "categoryName", MAX_CATEGORY_NAME_LEN))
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
        return Err(AppError::conflict("DUPLICATE_CATEGORY_CODE")
            .with("code", code)
            .with("fundCode", fund_code));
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
        return Err(AppError::not_found("COA_ACCOUNT_NOT_FOUND"));
    };
    if !coa.is_posting {
        return Err(AppError::bad_request("CATEGORY_ACCOUNT_NOT_POSTABLE"));
    }
    if require_active && !coa.is_active {
        return Err(AppError::bad_request("CATEGORY_ACCOUNT_NOT_POSTABLE"));
    }
    assert_category_coa_alignment(direction, coa.account_type)
}
