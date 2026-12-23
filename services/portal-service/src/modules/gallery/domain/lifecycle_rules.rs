use std::collections::HashSet;

use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::shared::visibility::ContentStatus;

pub(crate) fn validate_version(version: i32) -> Result<i32, AppError> {
    if version < 0 {
        return Err(AppError::bad_request("INVALID_REQUEST"));
    }
    Ok(version)
}

pub(crate) struct PublishSchedule {
    pub status: ContentStatus,
    pub published_at: Timestamp,
    pub scheduled_at: Option<Timestamp>,
}

pub(crate) fn validate_schedule_time(
    scheduled_at: Option<Timestamp>,
    now: Timestamp,
) -> Result<PublishSchedule, AppError> {
    match scheduled_at {
        Some(target) => {
            if target <= now {
                return Err(AppError::bad_request("PUBLISH_TIME_IN_PAST"));
            }
            Ok(PublishSchedule {
                status: ContentStatus::Scheduled,
                published_at: target,
                scheduled_at: Some(target),
            })
        }
        None => Ok(PublishSchedule {
            status: ContentStatus::Published,
            published_at: now,
            scheduled_at: None,
        }),
    }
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
