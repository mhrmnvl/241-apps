use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::accounts::find_account_by_id_tx;
use crate::modules::fee_configs::domain::{
    ActiveCheck, FeeTypeActiveChecks, FeeTypeRow, MAX_CODE_LEN, MAX_NAME_LEN,
    assert_non_negative_rupiah, validate_fee_type_refs, validate_required_text,
};
use crate::modules::fee_configs::dto::{FeeTypeDto, UpdateFeeTypeRequest};
use crate::modules::fee_configs::repo::fee_type_repo::{
    FeeTypeWriteInput, find_fee_type_by_code, find_fee_type_by_id_for_update_tx, update_fee_type_tx,
};
use crate::modules::funds::{find_category_by_id_tx, find_fund_by_id_tx};
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: UpdateFeeTypeRequest,
) -> Result<FeeTypeDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = find_fee_type_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis biaya tidak ditemukan"))?;

    let code = match req.code.as_deref() {
        Some(raw) => validate_required_text(raw, "Kode jenis biaya", MAX_CODE_LEN)?,
        None => existing.code.clone(),
    };
    let name = match req.name.as_deref() {
        Some(raw) => validate_required_text(raw, "Nama jenis biaya", MAX_NAME_LEN)?,
        None => existing.name.clone(),
    };
    let default_amount = match req.default_amount {
        Some(amt) => assert_non_negative_rupiah(amt, "defaultAmount")?,
        None => existing.default_amount,
    };

    let (fund_id, category_id, receivable_coa_id, revenue_coa_id) =
        validate_effective_refs_tx(&mut tx, &existing, &req).await?;

    if code != existing.code && find_fee_type_by_code(&mut *tx, &code).await?.is_some() {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode jenis biaya {code} sudah terdaftar"),
        });
    }

    let updated = update_fee_type_tx(
        &mut tx,
        id,
        &FeeTypeWriteInput {
            code,
            name,
            fund_id,
            category_id,
            receivable_coa_id,
            revenue_coa_id,
            billing_cycle: req.billing_cycle.unwrap_or(existing.billing_cycle),
            default_amount,
            is_active: req.is_active.unwrap_or(existing.is_active),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(FeeTypeDto::from(updated))
}

async fn validate_effective_refs_tx(
    tx: &mut Transaction<'_, Postgres>,
    existing: &FeeTypeRow,
    req: &UpdateFeeTypeRequest,
) -> Result<(Uuid, Uuid, Uuid, Uuid), AppError> {
    let fund_id = req.fund_id.unwrap_or(existing.fund_id);
    let category_id = req.category_id.unwrap_or(existing.category_id);
    let receivable_coa_id = req.receivable_coa_id.unwrap_or(existing.receivable_coa_id);
    let revenue_coa_id = req.revenue_coa_id.unwrap_or(existing.revenue_coa_id);
    let activating = req.is_active == Some(true);

    let fund = find_fund_by_id_tx(&mut **tx, fund_id).await?;
    let category = find_category_by_id_tx(&mut **tx, category_id).await?;
    let receivable_coa = find_account_by_id_tx(&mut **tx, receivable_coa_id).await?;
    let revenue_coa = find_account_by_id_tx(&mut **tx, revenue_coa_id).await?;
    validate_fee_type_refs(
        fund.as_ref(),
        category.as_ref(),
        receivable_coa.as_ref(),
        revenue_coa.as_ref(),
        FeeTypeActiveChecks {
            fund: ActiveCheck::from_flag(req.fund_id.is_some() || activating),
            category: ActiveCheck::from_flag(req.category_id.is_some() || activating),
            receivable_coa: ActiveCheck::from_flag(req.receivable_coa_id.is_some() || activating),
            revenue_coa: ActiveCheck::from_flag(req.revenue_coa_id.is_some() || activating),
        },
    )?;
    Ok((fund_id, category_id, receivable_coa_id, revenue_coa_id))
}
