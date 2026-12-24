use platform_core::error::AppError;
use platform_core::sql::contains_pattern;

use super::{MAX_NOTE_LEN, MAX_REJECTION_REASON_LEN, MAX_SEARCH_LEN};
use crate::shared::enums::CashierDepositStatus;

pub(crate) fn assert_editable_status(status: CashierDepositStatus) -> Result<(), AppError> {
    if !matches!(
        status,
        CashierDepositStatus::Draft | CashierDepositStatus::Rejected
    ) {
        return Err(AppError::conflict("DEPOSIT_NOT_EDITABLE"));
    }
    Ok(())
}

pub(crate) fn assert_submittable_status(
    status: CashierDepositStatus,
    has_items: bool,
) -> Result<(), AppError> {
    if status != CashierDepositStatus::Draft {
        return Err(AppError::conflict("DEPOSIT_NOT_DRAFT"));
    }
    if !has_items {
        return Err(AppError::conflict("DEPOSIT_EMPTY"));
    }
    Ok(())
}

pub(crate) fn assert_receivable_status(status: CashierDepositStatus) -> Result<(), AppError> {
    if status != CashierDepositStatus::Submitted {
        return Err(AppError::conflict("DEPOSIT_NOT_SUBMITTED"));
    }
    Ok(())
}

pub(crate) fn assert_rejectable_status(status: CashierDepositStatus) -> Result<(), AppError> {
    if status != CashierDepositStatus::Submitted {
        return Err(AppError::conflict("DEPOSIT_NOT_SUBMITTED"));
    }
    Ok(())
}

pub(crate) fn checked_sum_rupiah(amounts: impl IntoIterator<Item = i64>) -> Result<i64, AppError> {
    let mut total = 0_i64;
    for amount in amounts {
        total = total
            .checked_add(amount)
            .ok_or_else(|| AppError::bad_request("AMOUNT_TOO_LARGE"))?;
    }
    Ok(total)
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
    use super::*;

    #[test]
    fn enforces_deposit_state_transitions() {
        assert!(assert_editable_status(CashierDepositStatus::Draft).is_ok());
        assert!(assert_editable_status(CashierDepositStatus::Rejected).is_ok());
        assert!(assert_editable_status(CashierDepositStatus::Submitted).is_err());
        assert!(assert_submittable_status(CashierDepositStatus::Draft, true).is_ok());
        assert!(assert_submittable_status(CashierDepositStatus::Draft, false).is_err());
        assert!(assert_receivable_status(CashierDepositStatus::Submitted).is_ok());
        assert!(assert_receivable_status(CashierDepositStatus::Draft).is_err());
        assert!(assert_rejectable_status(CashierDepositStatus::Submitted).is_ok());
        assert!(assert_rejectable_status(CashierDepositStatus::Received).is_err());
    }
}
