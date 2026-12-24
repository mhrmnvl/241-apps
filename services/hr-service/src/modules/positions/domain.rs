use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::position_categories::domain::PositionCategoryDto;

pub(crate) const MAX_NAME_LEN: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "text", rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum OfficialCode {
    Principal,
    VicePrincipalCurriculum,
    VicePrincipalStudentAffairs,
    Treasurer,
}

impl OfficialCode {
    pub(crate) fn parse(raw: &str) -> Result<Self, AppError> {
        serde_json::from_value(raw.into())
            .map_err(|_| AppError::bad_request("INVALID_OFFICIAL_CODE"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PositionDto {
    pub id: Uuid,
    pub name: String,
    pub code: Option<OfficialCode>,
    pub is_active: bool,
    pub category: PositionCategoryDto,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreatePositionInput {
    pub name: String,
    pub code: Option<OfficialCode>,
    pub category_id: Uuid,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdatePositionInput {
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<OfficialCode>)]
    pub code: PatchField<OfficialCode>,
    pub category_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ListPositionsFilter {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

pub(crate) fn validate_name(raw: &str) -> Result<String, AppError> {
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
