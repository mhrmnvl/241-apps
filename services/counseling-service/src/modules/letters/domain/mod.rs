pub(crate) mod details;
pub(crate) mod details_validation;
pub(crate) mod letter_inputs;
pub(crate) mod letter_patch_inputs;
pub(crate) mod numbering;
pub(crate) mod settings_inputs;
pub(crate) mod snapshots;
pub(crate) mod types;

use service_kit::error::AppError;
use service_kit::patch::PatchField;

pub(crate) use details::LetterDetailsDto;
pub(crate) use letter_inputs::{CreateLetterInput, LetterSubjectInput, ListLettersFilter};
pub(crate) use letter_patch_inputs::{
    LinkEvidenceInput, UpdateLetterAttachmentInput, UpdateLetterInput, VoidLetterInput,
};
pub(crate) use numbering::{LetterNumberParams, format_letter_number};
pub(crate) use settings_inputs::{
    CreateSignerInput, UpdateLetterCounterInput, UpdateLetterSettingsInput, UpdateSignerInput,
};
pub(crate) use snapshots::{LetterSignerSnapshotDto, LetterheadDto, SignerPosition};
pub(crate) use types::{
    LetterAssetKind, LetterSortBy, LetterStatus, LetterSubjectKind, LetterType, SignerRoleSlot,
};

pub(super) fn check_len(value: &str, label: &str, max_chars: usize) -> Result<(), AppError> {
    if value.chars().count() > max_chars {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_chars));
    }
    Ok(())
}

pub(super) fn require_text(
    raw: &str,
    label: &str,
    max_chars: Option<usize>,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", label));
    }
    if let Some(limit) = max_chars {
        check_len(trimmed, label, limit)?;
    }
    Ok(trimmed.to_owned())
}

pub(super) fn trim_opt(
    raw: Option<String>,
    label: &str,
    max_chars: usize,
) -> Result<Option<String>, AppError> {
    let cleaned = raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    if let Some(ref val) = cleaned {
        check_len(val, label, max_chars)?;
    }
    Ok(cleaned)
}

pub(super) fn normalize_patch_text(
    field: PatchField<String>,
    label: &str,
    max_chars: usize,
) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref val) = normalized {
        check_len(val, label, max_chars)?;
    }
    Ok(normalized)
}

pub(crate) fn truncate_chars(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}
