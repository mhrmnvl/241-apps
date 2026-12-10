use chrono::{DateTime, Duration, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::inputs::ValidatedPostUpdate;
use super::mappers::PostRecord;
use crate::shared::error::PortalHttpError;
use crate::shared::visibility::ContentStatus;

pub(crate) fn validate_version(version: i32) -> Result<i32, AppError> {
    if version < 0 {
        return Err(AppError::bad_request("Versi konten tidak valid"));
    }
    Ok(version)
}

pub(crate) fn validate_publish_completeness(row: &PostRecord) -> Result<(), PortalHttpError> {
    let mut missing = Vec::new();
    if row.title.trim().is_empty() {
        missing.push("title".to_owned());
    }
    if row.summary.trim().is_empty() {
        missing.push("summary".to_owned());
    }
    if row.body.trim().is_empty() {
        missing.push("body".to_owned());
    }
    if row.category_id.is_none() {
        missing.push("categoryId".to_owned());
    }
    if row.cover_file_id.is_none() {
        missing.push("coverFileId".to_owned());
    } else if row
        .cover_alt_text
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        missing.push("coverAltText".to_owned());
    }
    if missing.is_empty() {
        return Ok(());
    }
    Err(PortalHttpError::unprocessable(
        "INCOMPLETE_CONTENT",
        "Konten belum lengkap untuk dipublikasikan",
        missing,
    ))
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

pub(crate) fn validate_restore_window(
    deleted_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<(), AppError> {
    let Some(deleted_ts) = deleted_at else {
        return Err(AppError::bad_request("Konten tidak dalam status terhapus"));
    };
    if now.signed_duration_since(deleted_ts) > Duration::days(30) {
        return Err(AppError::bad_request(
            "Konten yang dihapus lebih dari 30 hari tidak dapat dipulihkan",
        ));
    }
    Ok(())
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

fn apply_patch<T>(current: Option<T>, patch: PatchField<T>) -> Option<T> {
    match patch {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(value) => Some(value),
    }
}

pub(crate) struct MergedPostFields {
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub body: String,
    pub cover_file_id: Option<Uuid>,
    pub cover_alt_text: Option<String>,
    pub category_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
    pub attachment_file_id: Option<Uuid>,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub tags: Option<Vec<String>>,
    pub expected_version: i32,
}

pub(crate) fn merge_update_fields(
    existing: PostRecord,
    next_slug: String,
    cmd: ValidatedPostUpdate,
) -> MergedPostFields {
    MergedPostFields {
        title: cmd.title.unwrap_or(existing.title),
        slug: next_slug,
        summary: cmd.summary.unwrap_or(existing.summary),
        body: cmd.body.unwrap_or(existing.body),
        cover_file_id: apply_patch(existing.cover_file_id, cmd.cover_file_id),
        cover_alt_text: apply_patch(existing.cover_alt_text, cmd.cover_alt_text),
        category_id: apply_patch(existing.category_id, cmd.category_id),
        expires_at: apply_patch(existing.expires_at, cmd.expires_at),
        attachment_file_id: apply_patch(existing.attachment_file_id, cmd.attachment_file_id),
        meta_title: apply_patch(existing.meta_title, cmd.meta_title),
        meta_description: apply_patch(existing.meta_description, cmd.meta_description),
        tags: cmd.tags,
        expected_version: cmd.version,
    }
}
