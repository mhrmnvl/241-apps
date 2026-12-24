use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_CODE_LEN: usize = 30;
pub(crate) const MAX_NAME_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PositionCategoryDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreatePositionCategoryInput {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdatePositionCategoryInput {
    pub name: Option<String>,
}

pub(crate) fn validate_code(raw: &str) -> Result<String, AppError> {
    validate_text(raw, "code", MAX_CODE_LEN)
}

pub(crate) fn validate_name(raw: &str) -> Result<String, AppError> {
    validate_text(raw, "name", MAX_NAME_LEN)
}

fn validate_text(raw: &str, label: &str, max_len: usize) -> Result<String, AppError> {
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
