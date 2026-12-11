use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::inputs::{
    CreateAgendaInput, UpdateAgendaInput, ValidatedAgendaCreate, ValidatedAgendaUpdate,
};
use crate::shared::html_sanitizer::sanitize_html;
use crate::shared::slug::to_slug;
use crate::shared::visibility::ContentStatus;

const MAX_AGENDA_SLUG_LEN: usize = 220;

fn validate_required_text(raw: &str, max_len: usize, label: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > max_len {
        return Err(AppError::bad_request(format!(
            "{label} wajib diisi maksimal {max_len} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

fn validate_description_html(raw: &str) -> Result<String, AppError> {
    let sanitized = sanitize_html(raw);
    if sanitized.trim().is_empty() {
        return Err(AppError::bad_request("Deskripsi agenda tidak boleh kosong"));
    }
    Ok(sanitized)
}

fn validate_explicit_slug(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_AGENDA_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug agenda maksimal 220 karakter",
        ));
    }
    let slug = to_slug(trimmed);
    if slug.is_empty() || slug.len() > MAX_AGENDA_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug agenda tidak valid",
        ));
    }
    Ok(slug)
}

pub(crate) fn validate_time_range(
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
) -> Result<(), AppError> {
    if end_time <= start_time {
        return Err(AppError::bad_request(
            "Waktu selesai harus lebih besar dari waktu mulai",
        ));
    }
    Ok(())
}

pub(crate) fn validate_version(version: i32) -> Result<i32, AppError> {
    if version < 0 {
        return Err(AppError::bad_request("Versi agenda tidak valid"));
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

impl CreateAgendaInput {
    pub(crate) fn validate(self) -> Result<ValidatedAgendaCreate, AppError> {
        let title = validate_required_text(&self.title, 200, "Judul agenda")?;
        let base_slug = to_slug(&title);
        if base_slug.is_empty() {
            return Err(AppError::bad_request_code(
                "INVALID_SLUG",
                "Slug agenda tidak boleh kosong",
            ));
        }
        let description = validate_description_html(&self.description)?;
        validate_time_range(self.start_time, self.end_time)?;
        let location = validate_required_text(&self.location, 200, "Lokasi agenda")?;
        Ok(ValidatedAgendaCreate {
            title,
            base_slug,
            description,
            start_time: self.start_time,
            end_time: self.end_time,
            location,
            cover_file_id: self.cover_file_id,
        })
    }
}

impl UpdateAgendaInput {
    pub(crate) fn validate(self) -> Result<ValidatedAgendaUpdate, AppError> {
        let version = validate_version(self.version)?;
        let title = match self.title {
            Some(raw) => Some(validate_required_text(&raw, 200, "Judul agenda")?),
            None => None,
        };
        let slug = match self.slug {
            Some(raw) => Some(validate_explicit_slug(&raw)?),
            None => None,
        };
        let description = match self.description {
            Some(raw) => Some(validate_description_html(&raw)?),
            None => None,
        };
        let location = match self.location {
            Some(raw) => Some(validate_required_text(&raw, 200, "Lokasi agenda")?),
            None => None,
        };
        Ok(ValidatedAgendaUpdate {
            version,
            title,
            slug,
            description,
            start_time: self.start_time,
            end_time: self.end_time,
            location,
            cover_file_id: self.cover_file_id,
        })
    }
}
