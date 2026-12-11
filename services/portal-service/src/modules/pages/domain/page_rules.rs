use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::inputs::{CreatePageInput, UpdatePageInput, ValidatedPageCreate, ValidatedPageUpdate};
use super::models::PageRecord;
use crate::shared::html_sanitizer::sanitize_html;
use crate::shared::slug::to_slug;

const MAX_PAGE_SLUG_LEN: usize = 220;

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

fn validate_optional_text(
    raw: Option<String>,
    max_len: usize,
    label: &str,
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

fn validate_patch_text(
    field: PatchField<String>,
    max_len: usize,
    label: &str,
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

fn validate_body_html(raw: &str) -> Result<String, AppError> {
    let sanitized = sanitize_html(raw);
    if sanitized.trim().is_empty() {
        return Err(AppError::bad_request("Isi halaman tidak boleh kosong"));
    }
    Ok(sanitized)
}

fn validate_explicit_slug(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_PAGE_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug halaman maksimal 220 karakter",
        ));
    }
    let slug = to_slug(trimmed);
    if slug.is_empty() || slug.len() > MAX_PAGE_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug halaman tidak valid",
        ));
    }
    Ok(slug)
}

pub(crate) fn validate_version(version: i32) -> Result<i32, AppError> {
    if version < 0 {
        return Err(AppError::bad_request("Versi halaman tidak valid"));
    }
    Ok(version)
}

pub(crate) fn validate_publish_ready(row: &PageRecord) -> Result<(), AppError> {
    if row.title.trim().is_empty() || row.body.trim().is_empty() {
        return Err(AppError::bad_request(
            "Judul dan isi halaman wajib diisi sebelum dipublikasikan",
        ));
    }
    Ok(())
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

pub(crate) struct MergedPageFields {
    pub title: String,
    pub slug: String,
    pub body: String,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub expected_version: i32,
}

pub(crate) fn merge_page_update(
    existing: PageRecord,
    next_slug: String,
    cmd: ValidatedPageUpdate,
) -> MergedPageFields {
    MergedPageFields {
        title: cmd.title.unwrap_or(existing.title),
        slug: next_slug,
        body: cmd.body.unwrap_or(existing.body),
        meta_title: apply_patch(existing.meta_title, cmd.meta_title),
        meta_description: apply_patch(existing.meta_description, cmd.meta_description),
        expected_version: cmd.version,
    }
}

impl CreatePageInput {
    pub(crate) fn validate(self) -> Result<ValidatedPageCreate, AppError> {
        let title = validate_required_text(&self.title, 200, "Judul halaman")?;
        let base_slug = to_slug(&title);
        if base_slug.is_empty() {
            return Err(AppError::bad_request_code(
                "INVALID_SLUG",
                "Slug halaman tidak boleh kosong",
            ));
        }
        let body = validate_body_html(&self.body)?;
        let meta_title = validate_optional_text(self.meta_title, 200, "Meta title")?;
        let meta_description =
            validate_optional_text(self.meta_description, 300, "Meta description")?;
        Ok(ValidatedPageCreate {
            title,
            base_slug,
            body,
            meta_title,
            meta_description,
        })
    }
}

impl UpdatePageInput {
    pub(crate) fn validate(self) -> Result<ValidatedPageUpdate, AppError> {
        let version = validate_version(self.version)?;
        let title = match self.title {
            Some(raw) => Some(validate_required_text(&raw, 200, "Judul halaman")?),
            None => None,
        };
        let slug = match self.slug {
            Some(raw) => Some(validate_explicit_slug(&raw)?),
            None => None,
        };
        let body = match self.body {
            Some(raw) => Some(validate_body_html(&raw)?),
            None => None,
        };
        Ok(ValidatedPageUpdate {
            version,
            title,
            slug,
            body,
            meta_title: validate_patch_text(self.meta_title, 200, "Meta title")?,
            meta_description: validate_patch_text(self.meta_description, 300, "Meta description")?,
        })
    }
}
