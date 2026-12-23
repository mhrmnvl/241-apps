use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::position_categories::domain::PositionCategoryDto;

pub const MAX_NAME_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PositionDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
    pub category: PositionCategoryDto,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreatePositionInput {
    pub name: String,
    pub category_id: Uuid,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePositionInput {
    pub name: Option<String>,
    pub category_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct ListPositionsFilter {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

pub fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "name"));
    }
    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "name")
            .with("max", MAX_NAME_LEN));
    }
    Ok(trimmed.to_owned())
}
