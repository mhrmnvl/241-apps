use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::http_utils::require_trimmed_non_empty;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankAccountRow {
    pub id: Uuid,
    pub bank_name: String,
    pub account_number: String,
    pub account_holder: String,
    pub sort_order: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub(super) fn validate_bank_name(raw: &str) -> Result<String, AppError> {
    require_trimmed_non_empty(
        raw,
        100,
        "Nama bank wajib diisi",
        "Nama bank maksimal 100 karakter",
    )
}

pub(super) fn validate_account_number(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if !(5..=30).contains(&trimmed.len()) || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(AppError::bad_request(
            "accountNumber must be 5 to 30 digits",
        ));
    }
    Ok(trimmed.to_owned())
}

pub(super) fn validate_account_holder(raw: &str) -> Result<String, AppError> {
    require_trimmed_non_empty(
        raw,
        100,
        "Nama pemilik rekening wajib diisi",
        "Nama pemilik rekening maksimal 100 karakter",
    )
}

pub(super) fn validate_sort_order(value: i32) -> Result<i32, AppError> {
    if value < 0 {
        return Err(AppError::bad_request("Urutan tidak boleh negatif"));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_account_number_as_5_to_30_digits() {
        assert!(validate_account_number("7123456789").is_ok());
        assert!(validate_account_number("12345").is_ok());
        assert!(validate_account_number("1234").is_err());
        assert!(validate_account_number("12345abc").is_err());
        assert!(validate_account_number(&"1".repeat(31)).is_err());
    }
}
