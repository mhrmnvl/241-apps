use platform_core::error::AppError;
use platform_core::patch::PatchField;

use crate::shared::decree::{DecreeSections, validate_decree_sections};
use crate::shared::html_sanitizer::sanitize_html;

pub(crate) fn decree_sections_required_err() -> AppError {
    AppError::bad_request("DECREE_SECTIONS_INVALID")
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
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", label));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
    }
    Ok(trimmed.to_owned())
}

pub(super) fn optional_trimmed_notes(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

pub(super) fn sanitize_patch_html(field: PatchField<String>) -> PatchField<String> {
    match field {
        PatchField::Unchanged => PatchField::Unchanged,
        PatchField::Clear => PatchField::Clear,
        PatchField::Set(raw) => PatchField::Set(sanitize_html(&raw)),
    }
}

pub(crate) fn validate_void_reason(raw: &str) -> Result<String, AppError> {
    require_trimmed(raw, "cancelReason", 300)
}
