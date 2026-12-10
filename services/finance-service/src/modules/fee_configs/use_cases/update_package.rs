use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::fee_configs::domain::{
    FeePackageItemRow, FeePackageRow, MAX_CODE_LEN, MAX_DESCRIPTION_LEN, MAX_NAME_LEN,
    NormalizedPackageItem, PackageItemDraft, apply_optional_text_patch,
    assert_package_fee_types_valid, assert_valid_max_installment_semesters,
    normalize_and_validate_package_items, validate_required_text,
};
use crate::modules::fee_configs::dto::{
    FeePackageDto, FeePackageItemInput, UpdateFeePackageRequest,
};
use crate::modules::fee_configs::repo::fee_type_repo::find_fee_types_by_ids;
use crate::modules::fee_configs::repo::package_repo::{
    PackageWriteInput, find_package_by_code, find_package_by_id_for_update_tx, update_package_tx,
};
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    id: Uuid,
    req: UpdateFeePackageRequest,
) -> Result<FeePackageDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = find_package_by_id_for_update_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Paket biaya tidak ditemukan"))?;

    let replacement_items = validate_replacement_items_tx(
        &mut tx,
        req.items.as_deref(),
        req.is_active,
        &existing.items,
        existing.is_active,
    )
    .await?;
    let write_input = build_write_input(&existing, req)?;

    if write_input.code != existing.code
        && find_package_by_code(&mut *tx, &write_input.code)
            .await?
            .is_some()
    {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode paket biaya {} sudah terdaftar", write_input.code),
        });
    }

    let updated =
        update_package_tx(&mut tx, id, &write_input, replacement_items.as_deref()).await?;
    tx.commit().await?;
    Ok(FeePackageDto::from(updated))
}

fn build_write_input(
    existing: &FeePackageRow,
    req: UpdateFeePackageRequest,
) -> Result<PackageWriteInput, AppError> {
    let code = match req.code.as_deref() {
        Some(raw) => validate_required_text(raw, "Kode paket biaya", MAX_CODE_LEN)?,
        None => existing.code.clone(),
    };
    let name = match req.name.as_deref() {
        Some(raw) => validate_required_text(raw, "Nama paket biaya", MAX_NAME_LEN)?,
        None => existing.name.clone(),
    };
    let description = apply_optional_text_patch(
        existing.description.clone(),
        req.description,
        "Deskripsi",
        MAX_DESCRIPTION_LEN,
    )?;
    let max_installment_semesters = match req.max_installment_semesters {
        Some(v) => assert_valid_max_installment_semesters(v)?,
        None => existing.max_installment_semesters,
    };
    Ok(PackageWriteInput {
        code,
        name,
        description,
        max_installment_semesters,
        is_active: req.is_active.unwrap_or(existing.is_active),
    })
}

async fn validate_replacement_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    new_items: Option<&[FeePackageItemInput]>,
    new_is_active: Option<bool>,
    existing_items: &[FeePackageItemRow],
    was_active: bool,
) -> Result<Option<Vec<NormalizedPackageItem>>, AppError> {
    if let Some(items) = new_items {
        let drafts: Vec<PackageItemDraft> = items
            .iter()
            .map(|i| PackageItemDraft {
                fee_type_id: i.fee_type_id,
                amount: i.amount,
                sort_order: i.sort_order,
            })
            .collect();
        let normalized = normalize_and_validate_package_items(&drafts)?;
        let item_ids: Vec<Uuid> = normalized.iter().map(|i| i.fee_type_id).collect();
        let fee_types = find_fee_types_by_ids(&mut **tx, &item_ids).await?;
        assert_package_fee_types_valid(&item_ids, &fee_types, true)?;
        return Ok(Some(normalized));
    }
    if new_is_active == Some(true) && !was_active {
        let item_ids: Vec<Uuid> = existing_items.iter().map(|i| i.fee_type_id).collect();
        let fee_types = find_fee_types_by_ids(&mut **tx, &item_ids).await?;
        assert_package_fee_types_valid(&item_ids, &fee_types, true)?;
    }
    Ok(None)
}
