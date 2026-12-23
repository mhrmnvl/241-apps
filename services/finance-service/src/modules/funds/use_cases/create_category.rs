use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::accounts::find_account_by_id_tx;
use crate::modules::funds::domain::{
    MAX_CATEGORY_CODE_LEN, MAX_CATEGORY_NAME_LEN, assert_category_coa_alignment,
    validate_required_text,
};
use crate::modules::funds::dto::{CreateCategoryRequest, TransactionCategoryDto};
use crate::modules::funds::repo::{CategoryWriteInput, category_repo, fund_repo};
use crate::shared::enums::CategoryScope;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    fund_id: Uuid,
    input: CreateCategoryRequest,
) -> Result<TransactionCategoryDto, AppError> {
    let code = validate_required_text(&input.code, "categoryCode", MAX_CATEGORY_CODE_LEN)?;
    let name = validate_required_text(&input.name, "categoryName", MAX_CATEGORY_NAME_LEN)?;

    let Some(fund) = fund_repo::find_fund_by_id_tx(&state.pool, fund_id).await? else {
        return Err(AppError::not_found("FUND_NOT_FOUND"));
    };
    let Some(coa) = find_account_by_id_tx(&state.pool, input.coa_account_id).await? else {
        return Err(AppError::not_found("COA_ACCOUNT_NOT_FOUND"));
    };
    if !coa.is_posting || !coa.is_active {
        return Err(AppError::bad_request("CATEGORY_ACCOUNT_NOT_POSTABLE"));
    }
    assert_category_coa_alignment(input.direction, coa.account_type)?;

    if category_repo::find_by_code_in_fund(&state.pool, fund_id, &code)
        .await?
        .is_some()
    {
        return Err(AppError::conflict("DUPLICATE_CATEGORY_CODE")
            .with("code", &code)
            .with("fundCode", &fund.code));
    }

    let created = category_repo::create(
        &state.pool,
        &CategoryWriteInput {
            fund_id,
            code,
            name,
            direction: input.direction,
            scope: input.scope.unwrap_or(CategoryScope::General),
            coa_account_id: coa.id,
            is_active: input.is_active.unwrap_or(true),
        },
    )
    .await?;
    Ok(TransactionCategoryDto::from(created))
}
