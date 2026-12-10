use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use super::FeeTypeRow;
use crate::shared::money::assert_positive_rupiah;

#[derive(Debug, Clone, Copy)]
pub struct PackageItemDraft {
    pub fee_type_id: Uuid,
    pub amount: i64,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalizedPackageItem {
    pub fee_type_id: Uuid,
    pub amount: i64,
    pub sort_order: i32,
}

pub fn normalize_and_validate_package_items(
    items: &[PackageItemDraft],
) -> Result<Vec<NormalizedPackageItem>, AppError> {
    if items.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "Paket biaya harus memiliki minimal satu item",
        ));
    }
    let mut seen = HashSet::with_capacity(items.len());
    let mut normalized = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        if !seen.insert(item.fee_type_id) {
            return Err(AppError::bad_request_code(
                "INVALID_FEE_CONFIGURATION",
                "Terdapat duplikasi feeTypeId pada item paket biaya",
            ));
        }
        assert_positive_rupiah(item.amount, "amount")?;
        let default_order = i32::try_from(idx)
            .map_err(|_| AppError::bad_request("Jumlah item paket biaya melebihi batas"))?;
        let sort_order = item.sort_order.unwrap_or(default_order);
        if sort_order < 0 {
            return Err(AppError::bad_request("sortOrder tidak boleh negatif"));
        }
        normalized.push(NormalizedPackageItem {
            fee_type_id: item.fee_type_id,
            amount: item.amount,
            sort_order,
        });
    }
    Ok(normalized)
}

pub fn assert_package_fee_types_valid(
    fee_type_ids: &[Uuid],
    fee_types: &[FeeTypeRow],
    check_active: bool,
) -> Result<(), AppError> {
    let by_id: HashMap<Uuid, &FeeTypeRow> = fee_types.iter().map(|ft| (ft.id, ft)).collect();
    for id in fee_type_ids {
        let ft = by_id
            .get(id)
            .ok_or_else(|| AppError::not_found("Jenis biaya tidak ditemukan"))?;
        if check_active && !ft.is_active {
            return Err(AppError::bad_request_code(
                "INVALID_FEE_CONFIGURATION",
                format!("Jenis biaya {} sedang tidak aktif", ft.code),
            ));
        }
    }
    Ok(())
}

pub fn assert_valid_max_installment_semesters(value: i32) -> Result<i32, AppError> {
    if value < 1 {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "maxInstallmentSemesters minimal 1",
        ));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_package_items_and_installment_semesters() {
        let a = Uuid::new_v4();
        assert!(normalize_and_validate_package_items(&[]).is_err());
        let dup = normalize_and_validate_package_items(&[
            PackageItemDraft {
                fee_type_id: a,
                amount: 100_000,
                sort_order: None,
            },
            PackageItemDraft {
                fee_type_id: a,
                amount: 200_000,
                sort_order: None,
            },
        ]);
        assert!(matches!(
            dup,
            Err(AppError::BadRequest {
                code: Some(ref c),
                ..
            }) if c == "INVALID_FEE_CONFIGURATION"
        ));
        assert!(assert_valid_max_installment_semesters(0).is_err());
        assert_eq!(assert_valid_max_installment_semesters(4).ok(), Some(4));
    }
}
