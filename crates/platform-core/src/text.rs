use crate::error::AppError;
use crate::patch::PatchField;

fn check_length(text: &str, field: &str, max: usize) -> Result<(), AppError> {
    if text.chars().count() > max {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", field)
            .with("max", max));
    }
    Ok(())
}

pub fn optional_text(
    raw: Option<String>,
    field: &str,
    max: usize,
) -> Result<Option<String>, AppError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    check_length(text, field, max)?;
    Ok(Some(text.to_owned()))
}

pub fn patch_text(
    patch: PatchField<String>,
    field: &str,
    max: usize,
) -> Result<PatchField<String>, AppError> {
    let patch = patch.normalize();
    if let PatchField::Set(text) = &patch {
        check_length(text, field, max)?;
    }
    Ok(patch)
}
