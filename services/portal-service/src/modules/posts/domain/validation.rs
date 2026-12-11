use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::inputs::{CreatePostInput, UpdatePostInput, ValidatedPostCreate, ValidatedPostUpdate};
use super::lifecycle_rules::validate_version;
use crate::shared::html_sanitizer::sanitize_html;
use crate::shared::slug::to_slug;
use crate::shared::visibility::PostType;

const MAX_POST_SLUG_LEN: usize = 220;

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
        return Err(AppError::bad_request("Isi konten tidak boleh kosong"));
    }
    Ok(sanitized)
}

fn validate_explicit_slug(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_POST_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug konten maksimal 220 karakter",
        ));
    }
    let slug = to_slug(trimmed);
    if slug.is_empty() || slug.len() > MAX_POST_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug konten tidak valid",
        ));
    }
    Ok(slug)
}

fn derive_base_slug(title: &str) -> Result<String, AppError> {
    let slug = to_slug(title);
    if slug.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug konten tidak boleh kosong",
        ));
    }
    Ok(slug)
}

fn validate_type_specific_create(
    post_type: PostType,
    expires_at: Option<DateTime<Utc>>,
    attachment_file_id: Option<Uuid>,
) -> Result<(), AppError> {
    if post_type != PostType::Pengumuman && (expires_at.is_some() || attachment_file_id.is_some()) {
        return Err(AppError::bad_request(
            "expiresAt dan attachmentFileId hanya berlaku untuk PENGUMUMAN",
        ));
    }
    Ok(())
}

pub(crate) fn validate_type_specific_update(
    post_type: PostType,
    expires_at: &PatchField<DateTime<Utc>>,
    attachment_file_id: &PatchField<Uuid>,
) -> Result<(), AppError> {
    if post_type != PostType::Pengumuman
        && (expires_at.value().is_some() || attachment_file_id.value().is_some())
    {
        return Err(AppError::bad_request(
            "expiresAt dan attachmentFileId hanya berlaku untuk PENGUMUMAN",
        ));
    }
    Ok(())
}

impl CreatePostInput {
    pub(crate) fn validate(self) -> Result<ValidatedPostCreate, AppError> {
        validate_type_specific_create(self.post_type, self.expires_at, self.attachment_file_id)?;
        let title = validate_required_text(&self.title, 200, "Judul")?;
        let base_slug = derive_base_slug(&title)?;
        let summary = validate_required_text(&self.summary, 500, "Ringkasan")?;
        let body = validate_body_html(&self.body)?;
        let cover_alt_text =
            validate_optional_text(self.cover_alt_text, 300, "Teks alternatif sampul")?;
        let meta_title = validate_optional_text(self.meta_title, 200, "Meta title")?;
        let meta_description =
            validate_optional_text(self.meta_description, 300, "Meta description")?;
        Ok(ValidatedPostCreate {
            post_type: self.post_type,
            title,
            base_slug,
            summary,
            body,
            cover_file_id: self.cover_file_id,
            cover_alt_text,
            category_id: self.category_id,
            expires_at: self.expires_at,
            attachment_file_id: self.attachment_file_id,
            meta_title,
            meta_description,
            tags: self.tags.unwrap_or_default(),
        })
    }
}

impl UpdatePostInput {
    pub(crate) fn validate(self) -> Result<ValidatedPostUpdate, AppError> {
        let version = validate_version(self.version)?;
        let title = match self.title {
            Some(raw) => Some(validate_required_text(&raw, 200, "Judul")?),
            None => None,
        };
        let slug = match self.slug {
            Some(raw) => Some(validate_explicit_slug(&raw)?),
            None => None,
        };
        let summary = match self.summary {
            Some(raw) => Some(validate_required_text(&raw, 500, "Ringkasan")?),
            None => None,
        };
        let body = match self.body {
            Some(raw) => Some(validate_body_html(&raw)?),
            None => None,
        };
        Ok(ValidatedPostUpdate {
            version,
            title,
            slug,
            summary,
            body,
            cover_file_id: self.cover_file_id,
            cover_alt_text: validate_patch_text(
                self.cover_alt_text,
                300,
                "Teks alternatif sampul",
            )?,
            category_id: self.category_id,
            expires_at: self.expires_at,
            attachment_file_id: self.attachment_file_id,
            meta_title: validate_patch_text(self.meta_title, 200, "Meta title")?,
            meta_description: validate_patch_text(self.meta_description, 300, "Meta description")?,
            tags: self.tags,
        })
    }
}
