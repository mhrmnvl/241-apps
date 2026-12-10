use platform_core::error::AppError;

use super::{MAX_NOTE_LEN, MAX_REJECTION_REASON_LEN, MAX_SEARCH_LEN};
use crate::shared::enums::CashierDepositStatus;

pub fn assert_editable_status(status: CashierDepositStatus) -> Result<(), AppError> {
    if !matches!(
        status,
        CashierDepositStatus::Draft | CashierDepositStatus::Rejected
    ) {
        return Err(conflict_plain(
            "Hanya setoran berstatus DRAFT atau REJECTED yang dapat diubah",
        ));
    }
    Ok(())
}

pub fn assert_submittable_status(
    status: CashierDepositStatus,
    has_items: bool,
) -> Result<(), AppError> {
    if status != CashierDepositStatus::Draft {
        return Err(conflict_plain(
            "Hanya setoran berstatus DRAFT yang dapat diajukan ke bendahara",
        ));
    }
    if !has_items {
        return Err(conflict_plain(
            "Setoran tidak memiliki dokumen penerimaan tunai",
        ));
    }
    Ok(())
}

pub fn assert_receivable_status(status: CashierDepositStatus) -> Result<(), AppError> {
    if status != CashierDepositStatus::Submitted {
        return Err(conflict_plain(
            "Hanya setoran berstatus SUBMITTED yang dapat diterima bendahara",
        ));
    }
    Ok(())
}

pub fn assert_rejectable_status(status: CashierDepositStatus) -> Result<(), AppError> {
    if status != CashierDepositStatus::Submitted {
        return Err(conflict_plain(
            "Hanya setoran berstatus SUBMITTED yang dapat ditolak bendahara",
        ));
    }
    Ok(())
}

pub fn checked_sum_rupiah(amounts: impl IntoIterator<Item = i64>) -> Result<i64, AppError> {
    let mut total = 0_i64;
    for amount in amounts {
        total = total
            .checked_add(amount)
            .ok_or_else(|| AppError::bad_request("Total nominal setoran melebihi batas Rupiah"))?;
    }
    Ok(total)
}

pub fn validate_optional_note(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_NOTE_LEN {
        return Err(AppError::bad_request(format!(
            "Catatan maksimal {MAX_NOTE_LEN} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn validate_rejection_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(
            "Alasan penolakan setoran wajib diisi",
        ));
    }
    if trimmed.chars().count() > MAX_REJECTION_REASON_LEN {
        return Err(AppError::bad_request(format!(
            "Alasan penolakan maksimal {MAX_REJECTION_REASON_LEN} karakter"
        )));
    }
    Ok(trimmed.to_owned())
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

pub(super) fn conflict_plain(message: impl Into<String>) -> AppError {
    AppError::Conflict {
        code: None,
        message: message.into(),
    }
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
