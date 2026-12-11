use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{cap_slug, validate_trimmed_len};
use crate::shared::slug::to_slug;

const MAX_CATEGORY_SLUG_LEN: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostCategoryDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub display_order: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicPostCategoryDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub display_order: i32,
    pub published_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PostCategoryRefDto {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateCategoryInput {
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
    pub display_order: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCategoryInput {
    pub name: Option<String>,
    pub slug: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
    pub is_active: Option<bool>,
    pub display_order: Option<i32>,
}

pub(crate) struct ValidatedCategoryCreate {
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub display_order: i32,
}

pub(crate) struct ValidatedCategoryUpdate {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: PatchField<String>,
    pub is_active: Option<bool>,
    pub display_order: Option<i32>,
}

fn validate_explicit_category_slug(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_CATEGORY_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug kategori maksimal 120 karakter",
        ));
    }
    let slug = to_slug(trimmed);
    if slug.is_empty() || slug.len() > MAX_CATEGORY_SLUG_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug kategori tidak valid",
        ));
    }
    Ok(slug)
}

fn derive_category_slug(raw_slug: Option<&str>, name: &str) -> Result<String, AppError> {
    if let Some(explicit) = raw_slug.map(str::trim).filter(|s| !s.is_empty()) {
        return validate_explicit_category_slug(explicit);
    }
    let slug = cap_slug(to_slug(name), MAX_CATEGORY_SLUG_LEN);
    if slug.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_SLUG",
            "Slug kategori tidak boleh kosong",
        ));
    }
    Ok(slug)
}

fn normalize_opt_text(raw: Option<String>) -> Option<String> {
    raw.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

fn validate_display_order(order: i32) -> Result<i32, AppError> {
    if order < 0 {
        return Err(AppError::bad_request("Urutan tampil tidak boleh negatif"));
    }
    Ok(order)
}

impl CreateCategoryInput {
    pub(crate) fn validate(self) -> Result<ValidatedCategoryCreate, AppError> {
        let name = validate_trimmed_len(&self.name, 2, 100, "Nama kategori")?;
        let slug = derive_category_slug(self.slug.as_deref(), &name)?;
        let description = normalize_opt_text(self.description);
        let is_active = self.is_active.unwrap_or(true);
        let display_order = validate_display_order(self.display_order.unwrap_or(0))?;
        Ok(ValidatedCategoryCreate {
            name,
            slug,
            description,
            is_active,
            display_order,
        })
    }
}

impl UpdateCategoryInput {
    pub(crate) fn validate(self) -> Result<ValidatedCategoryUpdate, AppError> {
        let name = match self.name {
            Some(raw) => Some(validate_trimmed_len(&raw, 2, 100, "Nama kategori")?),
            None => None,
        };
        let slug = match self.slug {
            Some(raw) => Some(validate_explicit_category_slug(&raw)?),
            None => None,
        };
        let display_order = match self.display_order {
            Some(order) => Some(validate_display_order(order)?),
            None => None,
        };
        Ok(ValidatedCategoryUpdate {
            name,
            slug,
            description: self.description.normalize(),
            is_active: self.is_active,
            display_order,
        })
    }
}
