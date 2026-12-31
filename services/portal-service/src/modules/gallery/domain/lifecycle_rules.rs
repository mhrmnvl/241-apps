use std::collections::HashSet;

use service_kit::error::AppError;
use service_kit::patch::PatchField;
use uuid::Uuid;

pub(crate) fn validate_version(version: i32) -> Result<i32, AppError> {
    if version < 0 {
        return Err(AppError::bad_request("INVALID_REQUEST"));
    }
    Ok(version)
}

pub(crate) fn apply_patch<T>(current: Option<T>, patch: PatchField<T>) -> Option<T> {
    match patch {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(value) => Some(value),
    }
}

pub(crate) fn validate_reorder_ids(
    photo_ids: &[Uuid],
    existing_ids: &[Uuid],
) -> Result<(), AppError> {
    let mut seen = HashSet::with_capacity(photo_ids.len());
    let existing_set: HashSet<Uuid> = existing_ids.iter().copied().collect();
    for &id in photo_ids {
        if !seen.insert(id) {
            return Err(AppError::bad_request("DUPLICATE_PHOTO_IDS"));
        }
        if !existing_set.contains(&id) {
            return Err(AppError::bad_request("PHOTO_NOT_IN_ALBUM"));
        }
    }
    Ok(())
}
