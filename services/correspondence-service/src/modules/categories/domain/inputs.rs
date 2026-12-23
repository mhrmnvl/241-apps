use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::modules::categories::domain::models::{LetterLayoutType, validate_year};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryInput {
    pub name: String,
    pub code: String,
    pub default_layout: Option<LetterLayoutType>,
    pub number_pattern: Option<String>,
    pub sequence_padding: Option<i32>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateCategory {
    pub name: String,
    pub code: String,
    pub default_layout: LetterLayoutType,
    pub number_pattern: Option<String>,
    pub sequence_padding: i32,
    pub description: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCategoryInput {
    pub name: Option<String>,
    pub code: Option<String>,
    pub default_layout: Option<LetterLayoutType>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub number_pattern: PatchField<String>,
    pub sequence_padding: Option<i32>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
    pub is_active: Option<bool>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetCategorySequenceInput {
    pub year: Option<i32>,
    pub last_number: i32,
}

fn require_trimmed(raw: &str, label: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", label));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
    }
    Ok(trimmed.to_owned())
}

fn optional_trimmed(
    raw: Option<String>,
    label: &str,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_patch_text(
    field: PatchField<String>,
    label: &str,
    max_len: usize,
) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > max_len
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
    }
    Ok(normalized)
}

fn validate_range(value: i32, min: i32, max: i32, label: &str) -> Result<i32, AppError> {
    if !(min..=max).contains(&value) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", label)
            .with("min", min)
            .with("max", max));
    }
    Ok(value)
}

impl CreateCategoryInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateCategory, AppError> {
        let name = require_trimmed(&self.name, "categoryName", 100)?;
        let code = require_trimmed(&self.code, "categoryCode", 30)?;
        let number_pattern = optional_trimmed(self.number_pattern, "numberPattern", 120)?;
        let sequence_padding =
            validate_range(self.sequence_padding.unwrap_or(3), 1, 8, "numberPadding")?;
        let description = optional_trimmed(self.description, "categoryDescription", 300)?;
        let sort_order = validate_range(self.sort_order.unwrap_or(0), 0, 9999, "categoryOrder")?;
        Ok(ValidatedCreateCategory {
            name,
            code,
            default_layout: self.default_layout.unwrap_or_default(),
            number_pattern,
            sequence_padding,
            description,
            is_active: self.is_active.unwrap_or(true),
            sort_order,
        })
    }
}

impl UpdateCategoryInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(require_trimmed(&raw, "categoryName", 100)?);
        }
        if let Some(raw) = self.code {
            self.code = Some(require_trimmed(&raw, "categoryCode", 30)?);
        }
        self.number_pattern = validate_patch_text(self.number_pattern, "numberPattern", 120)?;
        if let Some(padding) = self.sequence_padding {
            self.sequence_padding = Some(validate_range(padding, 1, 8, "numberPadding")?);
        }
        self.description = validate_patch_text(self.description, "categoryDescription", 300)?;
        if let Some(order) = self.sort_order {
            self.sort_order = Some(validate_range(order, 0, 9999, "categoryOrder")?);
        }
        Ok(self)
    }
}

impl SetCategorySequenceInput {
    pub(crate) fn validate(self, default_year: i32) -> Result<(i32, i32), AppError> {
        let year = validate_year(self.year.unwrap_or(default_year))?;
        let last_number = validate_range(self.last_number, 0, 999_999, "lastSequence")?;
        Ok((year, last_number))
    }
}
