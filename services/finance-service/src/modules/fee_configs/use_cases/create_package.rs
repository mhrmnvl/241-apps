use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::fee_configs::domain::{
    MAX_CODE_LEN, MAX_DESCRIPTION_LEN, MAX_NAME_LEN, PackageItemDraft,
    assert_package_fee_types_valid, assert_valid_max_installment_semesters,
    normalize_and_validate_package_items, validate_optional_text, validate_required_text,
};
use crate::modules::fee_configs::dto::{CreateFeePackageRequest, FeePackageDto};
use crate::modules::fee_configs::repo::fee_type_repo::find_fee_types_by_ids;
use crate::modules::fee_configs::repo::package_repo::{
    PackageWriteInput, find_package_by_code, insert_package_tx,
};
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    req: CreateFeePackageRequest,
) -> Result<FeePackageDto, AppError> {
    let code = validate_required_text(&req.code, "Kode paket biaya", MAX_CODE_LEN)?;
    let name = validate_required_text(&req.name, "Nama paket biaya", MAX_NAME_LEN)?;
    let description =
        validate_optional_text(req.description.as_deref(), "Deskripsi", MAX_DESCRIPTION_LEN)?;
    let max_installment_semesters =
        assert_valid_max_installment_semesters(req.max_installment_semesters.unwrap_or(1))?;
    let drafts: Vec<PackageItemDraft> = req
        .items
        .iter()
        .map(|i| PackageItemDraft {
            fee_type_id: i.fee_type_id,
            amount: i.amount,
            sort_order: i.sort_order,
        })
        .collect();
    let items = normalize_and_validate_package_items(&drafts)?;
    let item_ids: Vec<Uuid> = items.iter().map(|i| i.fee_type_id).collect();

    let (duplicate, fee_types) = tokio::try_join!(
        find_package_by_code(&state.pool, &code),
        find_fee_types_by_ids(&state.pool, &item_ids),
    )?;
    assert_package_fee_types_valid(&item_ids, &fee_types, true)?;
    if duplicate.is_some() {
        return Err(AppError::Conflict {
            code: None,
            message: format!("Kode paket biaya {code} sudah terdaftar"),
        });
    }

    let mut tx = state.pool.begin().await?;
    let created = insert_package_tx(
        &mut tx,
        &PackageWriteInput {
            code,
            name,
            description,
            max_installment_semesters,
            is_active: req.is_active.unwrap_or(true),
        },
        &items,
    )
    .await?;
    tx.commit().await?;
    Ok(FeePackageDto::from(created))
}
