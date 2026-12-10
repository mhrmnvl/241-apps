use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionItemResponseDto {
    pub id: String,
    pub module: String,
    pub action: String,
    pub code: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionCatalogItemResponseDto {
    pub app: String,
    pub id: String,
    pub module: String,
    pub action: String,
    pub code: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionSyncResponseDto {
    pub message: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreatePermissionDto {
    pub module: String,
    pub action: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePermissionDto {
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AssignPermissionDto {
    pub permission_id: Uuid,
}

pub fn validate_segment(label: &str, raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 50
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(AppError::bad_request(format!(
            "{label} must be 1-50 lowercase letters, digits, or hyphens"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_description(raw: Option<&str>) -> Result<Option<String>, AppError> {
    match raw {
        Some(v) if v.trim().len() > 255 => Err(AppError::bad_request(
            "Description must be at most 255 characters",
        )),
        Some(v) => Ok(Some(v.trim().to_owned())),
        None => Ok(None),
    }
}
