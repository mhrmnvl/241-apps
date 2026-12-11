use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::shared::enums::{AccountType, FundRestriction, NormalBalance};

pub const MAX_CODE_LEN: usize = 20;
pub const MAX_NAME_LEN: usize = 150;
pub const MAX_SEARCH_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub restriction: Option<FundRestriction>,
    pub parent_id: Option<Uuid>,
    pub is_posting: bool,
    pub is_system: bool,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountUsage {
    pub has_children: bool,
    pub has_posting_references: bool,
}

impl AccountUsage {
    #[must_use]
    pub const fn any_used(&self) -> bool {
        self.has_children || self.has_posting_references
    }
}

#[derive(Debug, Default)]
pub struct AccountSystemPatch<'a> {
    pub code: Option<&'a str>,
    pub account_type: Option<AccountType>,
    pub normal_balance: Option<NormalBalance>,
    pub restriction: PatchField<FundRestriction>,
    pub parent_id: PatchField<Uuid>,
    pub is_posting: Option<bool>,
    pub is_active: Option<bool>,
}

#[must_use]
pub const fn default_normal_balance_for(account_type: AccountType) -> NormalBalance {
    match account_type {
        AccountType::Asset | AccountType::Expense => NormalBalance::Debit,
        AccountType::Liability | AccountType::NetAsset | AccountType::Revenue => {
            NormalBalance::Credit
        }
    }
}

pub fn validate_code(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Kode akun tidak boleh kosong"));
    }
    if trimmed.chars().count() > MAX_CODE_LEN {
        return Err(AppError::bad_request(format!(
            "Kode akun maksimal {MAX_CODE_LEN} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Nama akun tidak boleh kosong"));
    }
    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(AppError::bad_request(format!(
            "Nama akun maksimal {MAX_NAME_LEN} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_search(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LEN {
        return Err(AppError::bad_request(format!(
            "Kata kunci pencarian maksimal {MAX_SEARCH_LEN} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn apply_patch_field<T: Copy>(current: Option<T>, patch: &PatchField<T>) -> Option<T> {
    match patch {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(value) => Some(*value),
    }
}

pub fn assert_account_mutable_on_system(
    account: &AccountRow,
    patch: &AccountSystemPatch<'_>,
) -> Result<(), AppError> {
    if !account.is_system {
        return Ok(());
    }
    let next_restriction = apply_patch_field(account.restriction, &patch.restriction);
    let next_parent = apply_patch_field(account.parent_id, &patch.parent_id);
    let structural_changed = patch.code.is_some_and(|c| c != account.code)
        || patch
            .account_type
            .is_some_and(|t| t != account.account_type)
        || patch
            .normal_balance
            .is_some_and(|n| n != account.normal_balance)
        || next_restriction != account.restriction
        || next_parent != account.parent_id
        || patch.is_posting.is_some_and(|p| p != account.is_posting)
        || patch.is_active == Some(false);

    if structural_changed {
        return Err(AppError::conflict(
            "SYSTEM_ACCOUNT_IMMUTABLE",
            format!(
                "Akun sistem {} tidak boleh diubah struktur, tipe, hierarki, atau status aktifnya",
                account.code
            ),
        ));
    }
    Ok(())
}

pub fn assert_system_account_deletable(account: &AccountRow) -> Result<(), AppError> {
    if account.is_system {
        return Err(AppError::conflict(
            "SYSTEM_ACCOUNT_IMMUTABLE",
            format!("Akun sistem {} tidak dapat dihapus", account.code),
        ));
    }
    Ok(())
}

pub fn assert_parent_compatible(
    parent: &AccountRow,
    child_type: AccountType,
) -> Result<(), AppError> {
    if parent.is_posting {
        return Err(AppError::bad_request(
            "Akun induk harus berupa akun header (non-posting)",
        ));
    }
    if parent.account_type != child_type {
        return Err(AppError::bad_request(
            "Tipe akun anak harus sama dengan tipe akun induk",
        ));
    }
    Ok(())
}

pub fn assert_usage_allows_update(
    type_changed: bool,
    posting_changed: bool,
    new_is_posting: Option<bool>,
    usage: &AccountUsage,
) -> Result<(), AppError> {
    if type_changed && usage.any_used() {
        return Err(AppError::Conflict {
            code: None,
            message: "Tipe akun yang sudah digunakan tidak dapat diubah".to_owned(),
        });
    }
    if posting_changed && new_is_posting == Some(false) && usage.has_posting_references {
        return Err(AppError::Conflict {
            code: None,
            message: "Akun yang sudah digunakan tidak dapat diubah menjadi header".to_owned(),
        });
    }
    if posting_changed && new_is_posting == Some(true) && usage.has_children {
        return Err(AppError::Conflict {
            code: None,
            message: "Akun header yang memiliki sub-akun tidak dapat diubah menjadi posting"
                .to_owned(),
        });
    }
    Ok(())
}

pub fn assert_usage_allows_delete(usage: &AccountUsage) -> Result<(), AppError> {
    if usage.any_used() {
        return Err(AppError::Conflict {
            code: None,
            message: "Akun sudah digunakan dan tidak dapat dihapus; nonaktifkan saja".to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;

    fn sample_system_account() -> AccountRow {
        AccountRow {
            id: Uuid::new_v4(),
            code: "1101".to_owned(),
            name: "Kas Tunai".to_owned(),
            account_type: AccountType::Asset,
            normal_balance: NormalBalance::Debit,
            restriction: None,
            parent_id: Some(Uuid::new_v4()),
            is_posting: true,
            is_system: true,
            is_active: true,
            created_at: Timestamp::now(),
            updated_at: Timestamp::now(),
        }
    }

    #[test]
    fn computes_default_normal_balance_per_account_type() {
        assert_eq!(
            default_normal_balance_for(AccountType::Asset),
            NormalBalance::Debit
        );
        assert_eq!(
            default_normal_balance_for(AccountType::Expense),
            NormalBalance::Debit
        );
        assert_eq!(
            default_normal_balance_for(AccountType::Liability),
            NormalBalance::Credit
        );
        assert_eq!(
            default_normal_balance_for(AccountType::NetAsset),
            NormalBalance::Credit
        );
        assert_eq!(
            default_normal_balance_for(AccountType::Revenue),
            NormalBalance::Credit
        );
    }

    #[test]
    fn protects_system_account_structure_while_allowing_noop_or_name_only() {
        let acc = sample_system_account();
        assert!(assert_account_mutable_on_system(&acc, &AccountSystemPatch::default()).is_ok());
        assert!(
            assert_account_mutable_on_system(
                &acc,
                &AccountSystemPatch {
                    code: Some("1101"),
                    is_active: Some(true),
                    ..AccountSystemPatch::default()
                },
            )
            .is_ok()
        );

        let err = assert_account_mutable_on_system(
            &acc,
            &AccountSystemPatch {
                parent_id: PatchField::Clear,
                ..AccountSystemPatch::default()
            },
        );
        assert!(matches!(
            err,
            Err(AppError::Conflict {
                code: Some(ref code),
                ..
            }) if code == "SYSTEM_ACCOUNT_IMMUTABLE"
        ));

        let del_err = assert_system_account_deletable(&acc);
        assert!(matches!(
            del_err,
            Err(AppError::Conflict {
                code: Some(ref code),
                ..
            }) if code == "SYSTEM_ACCOUNT_IMMUTABLE"
        ));
    }

    #[test]
    fn enforces_code_and_name_bounds() {
        assert!(validate_code("   ").is_err());
        assert!(validate_code(&"1".repeat(21)).is_err());
        assert!(validate_code(" 1105 ").is_ok());
        assert!(validate_name("").is_err());
        assert!(validate_name(&"a".repeat(151)).is_err());
        assert!(validate_search(Some(&"x".repeat(101))).is_err());
    }
}
