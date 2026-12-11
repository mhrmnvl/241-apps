use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::inputs::{
    AddAlbumPhotoInput, CreateAlbumInput, UpdateAlbumInput, UpdateAlbumPhotoInput,
    ValidatedAlbumCreate, ValidatedAlbumPhotoAdd, ValidatedAlbumPhotoUpdate, ValidatedAlbumUpdate,
};
use super::lifecycle_rules::validate_version;
use crate::shared::slug::to_slug;

const MAX_ALBUM_SLUG_LEN: usize = 220;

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
    max_len: Option<usize>,
    label: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if let Some(limit) = max_len
        && trimmed.chars().count() > limit
    {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {limit} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

fn parse_flexible_date(raw: &str) -> Result<Date, AppError> {
    let trimmed = raw.trim();
    if trimmed.len() == 10
        && let Ok(date) = trimmed.parse::<Date>()
    {
        return Ok(date);
    }
    if let Ok(ts) = trimmed.parse::<jiff::Timestamp>() {
        return Ok(ts.to_zoned_datetime(jiff::tz::TimeZone::UTC).date());
    }
    Err(AppError::bad_request(
        "Format eventDate harus YYYY-MM-DD atau timestamp RFC3339",
    ))
}

fn validate_explicit_slug(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_ALBUM_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug album maksimal 220 karakter",
        ));
    }
    let slug = to_slug(trimmed);
    if slug.is_empty() || slug.len() > MAX_ALBUM_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug album tidak valid",
        ));
    }
    Ok(slug)
}

impl CreateAlbumInput {
    pub(crate) fn validate(self) -> Result<ValidatedAlbumCreate, AppError> {
        let title = validate_required_text(&self.title, 200, "Judul album")?;
        let base_slug = to_slug(&title);
        if base_slug.is_empty() {
            return Err(AppError::bad_request_code(
                "INVALID_SLUG",
                "Slug album tidak boleh kosong",
            ));
        }
        let description = validate_optional_text(self.description, None, "Deskripsi album")?;
        let event_date = parse_flexible_date(&self.event_date)?;
        Ok(ValidatedAlbumCreate {
            title,
            base_slug,
            description,
            event_date,
            cover_file_id: self.cover_file_id,
        })
    }
}

impl UpdateAlbumInput {
    pub(crate) fn validate(self) -> Result<ValidatedAlbumUpdate, AppError> {
        let version = validate_version(self.version)?;
        let title = match self.title {
            Some(raw) => Some(validate_required_text(&raw, 200, "Judul album")?),
            None => None,
        };
        let slug = match self.slug {
            Some(raw) => Some(validate_explicit_slug(&raw)?),
            None => None,
        };
        let event_date = match self.event_date {
            Some(raw) => Some(parse_flexible_date(&raw)?),
            None => None,
        };
        Ok(ValidatedAlbumUpdate {
            version,
            title,
            slug,
            description: self.description.normalize(),
            event_date,
            cover_file_id: self.cover_file_id,
        })
    }
}

impl AddAlbumPhotoInput {
    pub(crate) fn validate(self) -> Result<ValidatedAlbumPhotoAdd, AppError> {
        let alt_text = validate_required_text(&self.alt_text, 300, "Teks alternatif foto")?;
        let caption = validate_optional_text(self.caption, Some(300), "Keterangan foto")?;
        Ok(ValidatedAlbumPhotoAdd {
            file_id: self.file_id,
            caption,
            alt_text,
        })
    }
}

impl UpdateAlbumPhotoInput {
    pub(crate) fn validate(self) -> Result<ValidatedAlbumPhotoUpdate, AppError> {
        let caption = self.caption.normalize();
        if let PatchField::Set(ref text) = caption
            && text.chars().count() > 300
        {
            return Err(AppError::bad_request(
                "Keterangan foto maksimal 300 karakter",
            ));
        }
        let alt_text = match self.alt_text {
            Some(raw) => Some(validate_required_text(&raw, 300, "Teks alternatif foto")?),
            None => None,
        };
        Ok(ValidatedAlbumPhotoUpdate { caption, alt_text })
    }
}
