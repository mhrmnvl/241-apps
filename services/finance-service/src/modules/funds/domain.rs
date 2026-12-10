use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::shared::enums::{
    AccountType, CategoryDirection, CategoryScope, FundKind, FundRestriction,
};

pub const MAX_FUND_CODE_LEN: usize = 30;
pub const MAX_FUND_NAME_LEN: usize = 150;
pub const MAX_DESCRIPTION_LEN: usize = 1000;
pub const MAX_CATEGORY_CODE_LEN: usize = 50;
pub const MAX_CATEGORY_NAME_LEN: usize = 150;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FundRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub description: Option<String>,
    pub is_system: bool,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryRow {
    pub id: Uuid,
    pub fund_id: Uuid,
    pub code: String,
    pub name: String,
    pub direction: CategoryDirection,
    pub scope: CategoryScope,
    pub coa_account_id: Uuid,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FundUsage {
    pub has_journal_lines: bool,
    pub has_other_references: bool,
}

impl FundUsage {
    #[must_use]
    pub const fn any_used(&self) -> bool {
        self.has_journal_lines || self.has_other_references
    }
}

#[derive(Debug, Default)]
pub struct FundSystemPatch<'a> {
    pub code: Option<&'a str>,
    pub kind: Option<FundKind>,
    pub restriction: Option<FundRestriction>,
    pub is_active: Option<bool>,
}

pub fn validate_required_text(raw: &str, label: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} tidak boleh kosong")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_description(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request(format!(
            "Deskripsi maksimal {MAX_DESCRIPTION_LEN} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn apply_description_patch(
    current: Option<String>,
    patch: PatchField<String>,
) -> Result<Option<String>, AppError> {
    match patch.normalize() {
        PatchField::Unchanged => Ok(current),
        PatchField::Clear => Ok(None),
        PatchField::Set(value) => {
            if value.chars().count() > MAX_DESCRIPTION_LEN {
                return Err(AppError::bad_request(format!(
                    "Deskripsi maksimal {MAX_DESCRIPTION_LEN} karakter"
                )));
            }
            Ok(Some(value))
        }
    }
}

pub fn validate_sort_order(sort_order: i32) -> Result<i32, AppError> {
    if sort_order < 0 {
        return Err(AppError::bad_request("sortOrder tidak boleh negatif"));
    }
    Ok(sort_order)
}

pub fn assert_fund_mutable_on_system(
    fund: &FundRow,
    patch: &FundSystemPatch<'_>,
) -> Result<(), AppError> {
    if !fund.is_system {
        return Ok(());
    }
    let structural_changed = patch.code.is_some_and(|c| c != fund.code)
        || patch.kind.is_some_and(|k| k != fund.kind)
        || patch.restriction.is_some_and(|r| r != fund.restriction)
        || patch.is_active == Some(false);
    if structural_changed {
        return Err(AppError::conflict(
            "SYSTEM_FUND_IMMUTABLE",
            format!(
                "Dana sistem {} tidak boleh diubah kode, jenis, restriksi, atau dinonaktifkan",
                fund.code
            ),
        ));
    }
    Ok(())
}

pub fn assert_system_fund_deletable(fund: &FundRow) -> Result<(), AppError> {
    if fund.is_system {
        return Err(AppError::conflict(
            "SYSTEM_FUND_IMMUTABLE",
            format!("Dana sistem {} tidak dapat dihapus", fund.code),
        ));
    }
    Ok(())
}

pub fn assert_usage_allows_fund_delete(usage: &FundUsage) -> Result<(), AppError> {
    if usage.any_used() {
        return Err(AppError::Conflict {
            code: None,
            message: "Dana sudah digunakan dan tidak dapat dihapus; nonaktifkan saja".to_owned(),
        });
    }
    Ok(())
}

pub fn assert_category_coa_alignment(
    direction: CategoryDirection,
    coa_type: AccountType,
) -> Result<(), AppError> {
    if direction == CategoryDirection::Inflow && coa_type != AccountType::Revenue {
        return Err(AppError::bad_request_code(
            "CATEGORY_COA_MISMATCH",
            "Kategori transaksi INFLOW harus dipetakan ke akun COA REVENUE",
        ));
    }
    if direction == CategoryDirection::Outflow && coa_type != AccountType::Expense {
        return Err(AppError::bad_request_code(
            "CATEGORY_COA_MISMATCH",
            "Kategori transaksi OUTFLOW harus dipetakan ke akun COA EXPENSE",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    fn sample_system_fund() -> FundRow {
        FundRow {
            id: Uuid::new_v4(),
            code: "TABUNGAN".to_owned(),
            name: "Tabungan Santri".to_owned(),
            restriction: FundRestriction::Restricted,
            kind: FundKind::Savings,
            description: None,
            is_system: true,
            is_active: true,
            sort_order: 4,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn enforces_system_fund_immutability_and_allows_non_structural_edits() {
        let fund = sample_system_fund();
        assert!(assert_fund_mutable_on_system(&fund, &FundSystemPatch::default()).is_ok());
        assert!(
            assert_fund_mutable_on_system(
                &fund,
                &FundSystemPatch {
                    code: Some("TABUNGAN"),
                    kind: Some(FundKind::Savings),
                    restriction: Some(FundRestriction::Restricted),
                    is_active: Some(true),
                },
            )
            .is_ok()
        );

        let err = assert_fund_mutable_on_system(
            &fund,
            &FundSystemPatch {
                restriction: Some(FundRestriction::Unrestricted),
                ..FundSystemPatch::default()
            },
        );
        assert!(matches!(
            err,
            Err(AppError::Conflict {
                code: Some(ref code),
                ..
            }) if code == "SYSTEM_FUND_IMMUTABLE"
        ));

        let del_err = assert_system_fund_deletable(&fund);
        assert!(matches!(
            del_err,
            Err(AppError::Conflict {
                code: Some(ref code),
                ..
            }) if code == "SYSTEM_FUND_IMMUTABLE"
        ));
    }

    #[test]
    fn enforces_category_coa_alignment() {
        assert!(
            assert_category_coa_alignment(CategoryDirection::Inflow, AccountType::Revenue).is_ok()
        );
        assert!(
            assert_category_coa_alignment(CategoryDirection::Outflow, AccountType::Expense).is_ok()
        );
        for (dir, acc_type) in [
            (CategoryDirection::Inflow, AccountType::Expense),
            (CategoryDirection::Inflow, AccountType::Asset),
            (CategoryDirection::Outflow, AccountType::Revenue),
            (CategoryDirection::Outflow, AccountType::Liability),
        ] {
            let err = assert_category_coa_alignment(dir, acc_type);
            assert!(matches!(
                err,
                Err(AppError::BadRequest {
                    code: Some(ref code),
                    ..
                }) if code == "CATEGORY_COA_MISMATCH"
            ));
        }
    }

    #[test]
    fn rejects_negative_sort_order_and_oversized_description() {
        assert!(validate_sort_order(-1).is_err());
        assert_eq!(validate_sort_order(0).ok(), Some(0));
        assert!(validate_description(Some(&"a".repeat(1001))).is_err());
    }
}
