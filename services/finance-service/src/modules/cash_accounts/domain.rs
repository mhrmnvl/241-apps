use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::accounts::AccountRow;
use crate::shared::enums::{AccountType, CashAccountType};

pub const MAX_CODE_LEN: usize = 30;
pub const MAX_NAME_LEN: usize = 150;
pub const MAX_BANK_NAME_LEN: usize = 100;
pub const MAX_ACCOUNT_NUMBER_LEN: usize = 50;
pub const MAX_ACCOUNT_HOLDER_LEN: usize = 150;
pub const CASH_DEFAULT_LOCK_KEY: &str = "cash_account:default";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashAccountRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: CashAccountType,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub account_holder: Option<String>,
    pub coa_account_id: Uuid,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub fn validate_code(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "cashAccountCode"));
    }
    if trimmed.chars().count() > MAX_CODE_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "cashAccountCode")
            .with("max", MAX_CODE_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "cashAccountName"));
    }
    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "cashAccountName")
            .with("max", MAX_NAME_LEN));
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
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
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
                return Err(AppError::bad_request("FIELD_TOO_LONG")
                    .with("field", label)
                    .with("max", max_len));
            }
            Ok(Some(value))
        }
    }
}

pub fn assert_bindable_cash_coa(coa: &AccountRow) -> Result<(), AppError> {
    if coa.account_type != AccountType::Asset
        || !coa.is_posting
        || !coa.is_active
        || !coa.code.starts_with("11")
    {
        return Err(AppError::bad_request("CASH_ACCOUNT_NEEDS_ASSET_ACCOUNT"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;
    use crate::shared::enums::NormalBalance;

    fn sample_coa(
        code: &str,
        account_type: AccountType,
        is_posting: bool,
        is_active: bool,
    ) -> AccountRow {
        AccountRow {
            id: Uuid::new_v4(),
            code: code.to_owned(),
            name: "Sample".to_owned(),
            account_type,
            normal_balance: NormalBalance::Debit,
            restriction: None,
            parent_id: None,
            is_posting,
            is_system: false,
            is_active,
            created_at: Timestamp::now(),
            updated_at: Timestamp::now(),
        }
    }

    #[test]
    fn enforces_11xx_active_posting_asset_coa() {
        assert!(
            assert_bindable_cash_coa(&sample_coa("1102", AccountType::Asset, true, true)).is_ok()
        );
        assert!(
            assert_bindable_cash_coa(&sample_coa("1100", AccountType::Asset, false, true)).is_err()
        );
        assert!(
            assert_bindable_cash_coa(&sample_coa("1201", AccountType::Asset, true, true)).is_err()
        );
        assert!(
            assert_bindable_cash_coa(&sample_coa("1103", AccountType::Revenue, true, true))
                .is_err()
        );
        assert!(
            assert_bindable_cash_coa(&sample_coa("1104", AccountType::Asset, true, false)).is_err()
        );
    }

    #[test]
    fn normalizes_optional_text_and_patch_fields() -> Result<(), AppError> {
        assert_eq!(validate_optional_text(Some("   "), "Bank", 100)?, None);
        assert_eq!(
            validate_optional_text(Some(" BSI "), "Bank", 100)?,
            Some("BSI".to_owned())
        );
        assert!(validate_optional_text(Some(&"a".repeat(101)), "Bank", 100).is_err());
        assert_eq!(
            apply_optional_text_patch(Some("BSI".to_owned()), PatchField::Clear, "Bank", 100)?,
            None
        );
        assert_eq!(
            apply_optional_text_patch(
                Some("BSI".to_owned()),
                PatchField::Set("  ".to_owned()),
                "Bank",
                100,
            )?,
            None
        );
        assert_eq!(
            apply_optional_text_patch(Some("BSI".to_owned()), PatchField::Unchanged, "Bank", 100)?,
            Some("BSI".to_owned())
        );
        Ok(())
    }
}
