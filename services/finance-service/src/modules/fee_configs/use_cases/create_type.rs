use platform_core::error::AppError;

use crate::modules::accounts::find_account_by_id_tx;
use crate::modules::fee_configs::domain::{
    FeeTypeActiveChecks, MAX_CODE_LEN, MAX_NAME_LEN, assert_non_negative_rupiah,
    validate_fee_type_refs, validate_required_text,
};
use crate::modules::fee_configs::dto::{CreateFeeTypeRequest, FeeTypeDto};
use crate::modules::fee_configs::repo::fee_type_repo::{
    FeeTypeWriteInput, find_fee_type_by_code, insert_fee_type,
};
use crate::modules::funds::{find_category_by_id_tx, find_fund_by_id_tx};
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    req: CreateFeeTypeRequest,
) -> Result<FeeTypeDto, AppError> {
    let code = validate_required_text(&req.code, "Kode jenis biaya", MAX_CODE_LEN)?;
    let name = validate_required_text(&req.name, "Nama jenis biaya", MAX_NAME_LEN)?;
    let default_amount = assert_non_negative_rupiah(req.default_amount, "defaultAmount")?;

    let (fund, category, receivable_coa, revenue_coa, duplicate) = tokio::try_join!(
        find_fund_by_id_tx(&state.pool, req.fund_id),
        find_category_by_id_tx(&state.pool, req.category_id),
        find_account_by_id_tx(&state.pool, req.receivable_coa_id),
        find_account_by_id_tx(&state.pool, req.revenue_coa_id),
        find_fee_type_by_code(&state.pool, &code),
    )?;

    validate_fee_type_refs(
        fund.as_ref(),
        category.as_ref(),
        receivable_coa.as_ref(),
        revenue_coa.as_ref(),
        FeeTypeActiveChecks::all(),
    )?;

    if duplicate.is_some() {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode jenis biaya {code} sudah terdaftar"),
        });
    }

    let created = insert_fee_type(
        &state.pool,
        &FeeTypeWriteInput {
            code,
            name,
            fund_id: req.fund_id,
            category_id: req.category_id,
            receivable_coa_id: req.receivable_coa_id,
            revenue_coa_id: req.revenue_coa_id,
            billing_cycle: req.billing_cycle,
            default_amount,
            is_active: req.is_active.unwrap_or(true),
        },
    )
    .await?;
    Ok(FeeTypeDto::from(created))
}
