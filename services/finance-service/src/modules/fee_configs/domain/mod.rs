pub mod concession_policy;
pub mod package_policy;
pub mod policy;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

pub use concession_policy::{assert_valid_concession_rule, compute_concession_amount};
pub use package_policy::{
    NormalizedPackageItem, PackageItemDraft, assert_package_fee_types_valid,
    assert_valid_max_installment_semesters, normalize_and_validate_package_items,
};
pub use policy::{ActiveCheck, FeeTypeActiveChecks, validate_fee_type_refs};

use crate::shared::enums::{BillingCycle, DiscountType};

pub const MAX_CODE_LEN: usize = 50;
pub const MAX_NAME_LEN: usize = 150;
pub const MAX_DESCRIPTION_LEN: usize = 1000;
pub const MAX_REASON_LEN: usize = 1000;
pub const MAX_SEARCH_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeeTypeRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub receivable_coa_id: Uuid,
    pub revenue_coa_id: Uuid,
    pub billing_cycle: BillingCycle,
    pub default_amount: i64,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeePackageItemRow {
    pub id: Uuid,
    pub fee_package_id: Uuid,
    pub fee_type_id: Uuid,
    pub amount: i64,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeePackageRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub max_installment_semesters: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<FeePackageItemRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcessionRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub fee_type_id: Uuid,
    pub discount_type: DiscountType,
    pub discount_value: i64,
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub reason: String,
    pub is_active: bool,
    pub approved_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

pub fn validate_optional_text(
    raw: Option<&str>,
    label: &str,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn apply_optional_text_patch(
    current: Option<String>,
    patch: PatchField<String>,
    label: &str,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    match patch.normalize() {
        PatchField::Unchanged => Ok(current),
        PatchField::Clear => Ok(None),
        PatchField::Set(value) => {
            if value.chars().count() > max_len {
                return Err(AppError::bad_request(format!(
                    "{label} maksimal {max_len} karakter"
                )));
            }
            Ok(Some(value))
        }
    }
}

pub fn normalize_search_pattern(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LEN {
        return Err(AppError::bad_request(format!(
            "Kata kunci pencarian maksimal {MAX_SEARCH_LEN} karakter"
        )));
    }
    let mut escaped = String::with_capacity(trimmed.len() + 2);
    escaped.push('%');
    for ch in trimmed.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('%');
    Ok(Some(escaped))
}

pub fn assert_non_negative_rupiah(amount: i64, field: &str) -> Result<i64, AppError> {
    if amount < 0 {
        return Err(AppError::bad_request(format!(
            "{field} tidak boleh negatif"
        )));
    }
    Ok(amount)
}
