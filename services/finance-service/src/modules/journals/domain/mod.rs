mod opening_balance;
mod reversal;

use platform_core::error::AppError;

pub use opening_balance::{
    OpeningAccountRef, OpeningBalanceBucket, OpeningFundRef, OpeningLineCandidate,
    build_opening_offset_lines, compute_opening_buckets, validate_opening_line_amounts,
    validate_opening_references,
};
pub use reversal::{assert_directly_reversible, resolve_subledger_void_endpoint};

const MAX_DESCRIPTION_LEN: usize = 1000;
const MAX_REASON_LEN: usize = 500;
const MAX_MEMO_LEN: usize = 500;

pub fn validate_description(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Deskripsi jurnal wajib diisi"));
    }
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::bad_request(
            "Deskripsi jurnal maksimal 1000 karakter",
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_reason(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(
            "Alasan pembalikan jurnal wajib diisi",
        ));
    }
    if trimmed.chars().count() > MAX_REASON_LEN {
        return Err(AppError::bad_request(
            "Alasan pembalikan jurnal maksimal 500 karakter",
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_memo(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_MEMO_LEN {
        return Err(AppError::bad_request("Memo baris maksimal 500 karakter"));
    }
    Ok(Some(trimmed.to_owned()))
}
