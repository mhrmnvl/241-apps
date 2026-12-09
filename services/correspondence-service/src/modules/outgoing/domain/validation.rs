use platform_core::error::AppError;
use platform_core::patch::PatchField;

use crate::shared::decree::{DecreeSections, validate_decree_sections};
use crate::shared::html_sanitizer::sanitize_html;

pub(crate) fn decree_sections_required_err() -> AppError {
    AppError::bad_request_code(
        "DECREE_SECTIONS_INVALID",
        "Struktur Surat Keputusan wajib diisi untuk layout DECREE",
    )
}

pub(crate) fn require_valid_decree_sections(
    sections: Option<&DecreeSections>,
) -> Result<DecreeSections, AppError> {
    let raw = sections.ok_or_else(decree_sections_required_err)?;
    validate_decree_sections(raw)
}

pub(super) fn require_trimmed(raw: &str, label: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub(super) fn optional_trimmed(
    raw: Option<String>,
    label: &str,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(super) fn optional_trimmed_notes(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

pub(super) fn validate_patch_text(
    field: PatchField<String>,
    label: &str,
    max_len: usize,
) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > max_len
    {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(normalized)
}

pub(super) fn sanitize_patch_html(field: PatchField<String>) -> PatchField<String> {
    match field {
        PatchField::Unchanged => PatchField::Unchanged,
        PatchField::Clear => PatchField::Clear,
        PatchField::Set(raw) => PatchField::Set(sanitize_html(&raw)),
    }
}

pub(crate) fn validate_void_reason(raw: &str) -> Result<String, AppError> {
    require_trimmed(raw, "Alasan pembatalan", 300)
}
