use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use platform_core::text::{optional_text, patch_text};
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
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("min", 1)
            .with("field", label)
            .with("max", max_len));
    }
    Ok(trimmed.to_owned())
}

fn validate_body_html(raw: &str) -> Result<String, AppError> {
    let sanitized = sanitize_html(raw);
    if sanitized.trim().is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "postBody"));
    }
    Ok(sanitized)
}

fn validate_explicit_slug(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_POST_SLUG_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "slug")
            .with("max", 220));
    }
    let slug = to_slug(trimmed);
    if slug.is_empty() || slug.len() > MAX_POST_SLUG_LEN {
        return Err(AppError::bad_request("INVALID_SLUG"));
    }
    Ok(slug)
}

fn derive_base_slug(title: &str) -> Result<String, AppError> {
    let slug = to_slug(title);
    if slug.is_empty() {
        return Err(AppError::bad_request("INVALID_SLUG"));
    }
    Ok(slug)
}

fn validate_type_specific_create(
    post_type: PostType,
    expires_at: Option<Timestamp>,
    attachment_file_id: Option<Uuid>,
) -> Result<(), AppError> {
    if post_type != PostType::Announcement && (expires_at.is_some() || attachment_file_id.is_some())
    {
        return Err(AppError::bad_request("ANNOUNCEMENT_ONLY_FIELDS"));
    }
    Ok(())
}

pub(crate) fn validate_type_specific_update(
    post_type: PostType,
    expires_at: &PatchField<Timestamp>,
    attachment_file_id: &PatchField<Uuid>,
) -> Result<(), AppError> {
    if post_type != PostType::Announcement
        && (expires_at.value().is_some() || attachment_file_id.value().is_some())
    {
        return Err(AppError::bad_request("ANNOUNCEMENT_ONLY_FIELDS"));
    }
    Ok(())
}

impl CreatePostInput {
    pub(crate) fn validate(self) -> Result<ValidatedPostCreate, AppError> {
        validate_type_specific_create(self.post_type, self.expires_at, self.attachment_file_id)?;
        let title = validate_required_text(&self.title, 200, "postTitle")?;
        let base_slug = derive_base_slug(&title)?;
        let summary = validate_required_text(&self.summary, 500, "excerpt")?;
        let body = validate_body_html(&self.body)?;
        let cover_alt_text = optional_text(self.cover_alt_text, "coverAltText", 300)?;
        let meta_title = optional_text(self.meta_title, "metaTitle", 200)?;
        let meta_description = optional_text(self.meta_description, "metaDescription", 300)?;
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
            Some(raw) => Some(validate_required_text(&raw, 200, "postTitle")?),
            None => None,
        };
        let slug = match self.slug {
            Some(raw) => Some(validate_explicit_slug(&raw)?),
            None => None,
        };
        let summary = match self.summary {
            Some(raw) => Some(validate_required_text(&raw, 500, "excerpt")?),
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
            cover_alt_text: patch_text(self.cover_alt_text, "coverAltText", 300)?,
            category_id: self.category_id,
            expires_at: self.expires_at,
            attachment_file_id: self.attachment_file_id,
            meta_title: patch_text(self.meta_title, "metaTitle", 200)?,
            meta_description: patch_text(self.meta_description, "metaDescription", 300)?,
            tags: self.tags,
        })
    }
}
