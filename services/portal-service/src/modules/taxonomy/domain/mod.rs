mod categories;
mod tags;

use platform_core::error::AppError;

pub(crate) use categories::{
    CreateCategoryInput, PostCategoryDto, PostCategoryRefDto, PublicPostCategoryDto,
    UpdateCategoryInput, ValidatedCategoryCreate, ValidatedCategoryUpdate,
};
pub(crate) use tags::{
    CreateTagInput, PostTagDto, PostTagRefDto, TagSearchQuery, UpdateTagInput, ValidatedTag,
    dedup_tags_for_resolve, escape_like_pattern, validate_tag_name_and_slug, validate_tag_rename,
};

pub(super) fn cap_slug(slug: String, max_len: usize) -> String {
    if slug.len() <= max_len {
        return slug;
    }
    let prefix = slug.get(..max_len).unwrap_or(&slug);
    prefix.trim_end_matches('-').to_owned()
}

pub(super) fn validate_trimmed_len(
    raw: &str,
    min: usize,
    max: usize,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count < min || count > max {
        return Err(AppError::bad_request(format!(
            "{label} harus antara {min} hingga {max} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}
