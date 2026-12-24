use platform_core::sql::contains_pattern;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::{
    MAX_NOTE_LEN, MAX_REJECTION_REASON_LEN, MAX_SEARCH_LEN, TransferConfirmationItemInput,
};
use crate::modules::bills::{BillRow, compute_bill_item_remaining};
use crate::modules::cash_accounts::CashAccountRow;
use crate::shared::enums::{BillStatus, CashAccountType, TransferConfirmationStatus};
use crate::shared::money::assert_positive_rupiah;

pub(crate) fn validate_create_items(
    items: &[TransferConfirmationItemInput],
) -> Result<(), AppError> {
    if items.is_empty() {
        return Err(AppError::bad_request("NO_BILL_ITEM_SELECTED"));
    }
    let mut seen = HashSet::with_capacity(items.len());
    for item in items {
        assert_positive_rupiah(item.amount, "amount")?;
        if !seen.insert(item.bill_item_id) {
            return Err(AppError::bad_request("DUPLICATE_BILL_ITEM"));
        }
    }
    Ok(())
}

pub(crate) fn validate_optional_note(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_NOTE_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "notes")
            .with("max", MAX_NOTE_LEN));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn resolve_override_note(
    current: Option<String>,
    patch: PatchField<String>,
) -> Result<Option<String>, AppError> {
    match patch.normalize() {
        PatchField::Unchanged => Ok(current),
        PatchField::Clear => Ok(None),
        PatchField::Set(value) => validate_optional_note(Some(&value)),
    }
}

pub(crate) fn validate_rejection_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "rejectReason"));
    }
    if trimmed.chars().count() > MAX_REJECTION_REASON_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "rejectReason")
            .with("max", MAX_REJECTION_REASON_LEN));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn validate_target_bank_account(
    account: Option<CashAccountRow>,
) -> Result<CashAccountRow, AppError> {
    let account = account
        .filter(|a| a.is_active)
        .ok_or_else(|| AppError::not_found("TARGET_BANK_ACCOUNT_NOT_FOUND"))?;
    if account.account_type != CashAccountType::Bank {
        return Err(AppError::bad_request("TARGET_NOT_BANK_ACCOUNT"));
    }
    Ok(account)
}

pub(crate) fn validate_create_bills<S: BuildHasher>(
    payer_user_id: Uuid,
    items: &[TransferConfirmationItemInput],
    bills_by_id: &HashMap<Uuid, BillRow, S>,
) -> Result<i64, AppError> {
    let mut total = 0_i64;
    for item in items {
        validate_single_bill_item(payer_user_id, item, bills_by_id)?;
        total = total
            .checked_add(item.amount)
            .ok_or_else(|| AppError::bad_request("AMOUNT_TOO_LARGE"))?;
    }
    Ok(total)
}

fn validate_single_bill_item<S: BuildHasher>(
    payer_user_id: Uuid,
    item: &TransferConfirmationItemInput,
    bills_by_id: &HashMap<Uuid, BillRow, S>,
) -> Result<(), AppError> {
    let bill = bills_by_id
        .get(&item.bill_id)
        .filter(|b| b.payer_user_id == payer_user_id)
        .ok_or_else(|| AppError::not_found("BILL_NOT_FOUND"))?;
    if bill.status == BillStatus::Voided {
        return Err(AppError::conflict("BILL_ALREADY_VOIDED"));
    }
    let bill_item = bill
        .items
        .iter()
        .find(|candidate| candidate.id == item.bill_item_id)
        .ok_or_else(|| AppError::not_found("BILL_ITEM_NOT_FOUND"))?;
    if bill_item.is_voided {
        return Err(AppError::conflict("BILL_ITEM_ALREADY_VOIDED"));
    }
    if item.amount > compute_bill_item_remaining(bill_item) {
        return Err(
            AppError::conflict("OVERPAYMENT_NOT_ALLOWED").with("billItem", &bill_item.description)
        );
    }
    Ok(())
}

pub(crate) fn assert_pending_status(status: TransferConfirmationStatus) -> Result<(), AppError> {
    if status != TransferConfirmationStatus::Pending {
        return Err(AppError::conflict("TRANSFER_ALREADY_REVIEWED"));
    }
    Ok(())
}

pub(crate) fn sort_bank_accounts(accounts: &mut [CashAccountRow]) {
    accounts.sort_by(|a, b| {
        b.is_default
            .cmp(&a.is_default)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
}

pub(crate) fn normalize_search_pattern(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LEN {
        return Err(AppError::bad_request("SEARCH_TOO_LONG").with("max", MAX_SEARCH_LEN));
    }
    Ok(contains_pattern(Some(trimmed)))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_items_rejection_reason_and_pending_status() -> TestResult {
        assert!(validate_create_items(&[]).is_err());
        let bill_id = Uuid::new_v4();
        let item_id = Uuid::new_v4();
        let dup = vec![
            TransferConfirmationItemInput {
                bill_id,
                bill_item_id: item_id,
                amount: 100_000,
            },
            TransferConfirmationItemInput {
                bill_id,
                bill_item_id: item_id,
                amount: 50_000,
            },
        ];
        assert!(validate_create_items(&dup).is_err());
        assert!(validate_rejection_reason("   ").is_err());
        assert_eq!(
            validate_rejection_reason("  Mutasi tidak cocok  ")?,
            "Mutasi tidak cocok"
        );
        assert!(assert_pending_status(TransferConfirmationStatus::Pending).is_ok());
        let err = assert_pending_status(TransferConfirmationStatus::Approved)
            .err()
            .ok_or("expected conflict")?;
        assert_eq!(err.status_code(), StatusCode::CONFLICT);
        Ok(())
    }

    #[test]
    fn resolves_note_override_variants() -> TestResult {
        assert_eq!(
            resolve_override_note(Some("orig".to_owned()), PatchField::Unchanged)?,
            Some("orig".to_owned())
        );
        assert_eq!(
            resolve_override_note(Some("orig".to_owned()), PatchField::Clear)?,
            None
        );
        assert_eq!(
            resolve_override_note(
                Some("orig".to_owned()),
                PatchField::Set("  new  ".to_owned())
            )?,
            Some("new".to_owned())
        );
        Ok(())
    }
}
