use std::collections::HashSet;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::shared::visibility::ContentStatus;

pub(crate) fn validate_version(version: i32) -> Result<i32, AppError> {
    if version < 0 {
        return Err(AppError::bad_request("Versi album tidak valid"));
    }
    Ok(version)
}

pub(crate) struct PublishSchedule {
    pub status: ContentStatus,
    pub published_at: DateTime<Utc>,
    pub scheduled_at: Option<DateTime<Utc>>,
}

pub(crate) fn validate_schedule_time(
    scheduled_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<PublishSchedule, AppError> {
    match scheduled_at {
        Some(target) => {
            if target <= now {
                return Err(AppError::bad_request(
                    "Waktu jadwal publikasi harus lebih besar dari waktu sekarang",
                ));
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

pub(crate) fn normalize_pagination(
    page: Option<i64>,
    limit: Option<i64>,
    default_limit: i64,
    max_limit: i64,
) -> (i64, i64, i64) {
    let page = page.unwrap_or(1).max(1);
    let limit = limit.unwrap_or(default_limit).clamp(1, max_limit);
    let offset = (page - 1).saturating_mul(limit);
    (page, limit, offset)
}

pub(crate) fn escape_like_pattern(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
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
    Some(escaped)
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
            return Err(AppError::bad_request("Terdapat ID foto duplikat"));
        }
        if !existing_set.contains(&id) {
            return Err(AppError::bad_request("Foto tidak ditemukan pada album ini"));
        }
    }
    Ok(())
}
