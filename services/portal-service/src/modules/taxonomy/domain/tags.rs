use std::collections::HashSet;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{cap_slug, validate_trimmed_len};
use crate::shared::slug::to_slug;

const MAX_TAG_SLUG_LEN: usize = 80;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostTagDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostTagRefDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateTagInput {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateTagInput {
    pub name: String,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TagSearchQuery {
    pub search: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedTag {
    pub name: String,
    pub slug: String,
}

pub(crate) fn validate_tag_name_and_slug(raw: &str) -> Result<ValidatedTag, AppError> {
    let name = validate_trimmed_len(raw, 2, 60, "Nama tag")?;
    let slug = cap_slug(to_slug(&name), MAX_TAG_SLUG_LEN);
    if slug.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug tag tidak boleh kosong",
        ));
    }
    Ok(ValidatedTag { name, slug })
}

pub(crate) fn validate_tag_rename(raw: &str) -> Result<String, AppError> {
    validate_trimmed_len(raw, 2, 60, "Nama tag")
}

#[allow(dead_code, reason = "consumed by posts module")]
pub(crate) fn dedup_tags_for_resolve(names: &[String]) -> Result<Vec<ValidatedTag>, AppError> {
    let mut seen = HashSet::with_capacity(names.len());
    let mut out = Vec::with_capacity(names.len());
    for raw in names {
        let tag = validate_tag_name_and_slug(raw)?;
        if seen.insert(tag.slug.clone()) {
            out.push(tag);
        }
    }
    Ok(out)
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
