use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub const MIN_DEVICE_NAME_LEN: usize = 2;
pub const MAX_DEVICE_NAME_LEN: usize = 100;
pub const MAX_DEVICE_LOCATION_LEN: usize = 150;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeviceDto {
    pub id: Uuid,
    pub name: String,
    pub location: Option<String>,
    pub is_active: bool,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub token_issued_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeviceWithTokenDto {
    pub device: DeviceDto,
    pub token: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeviceInput {
    pub name: String,
    #[serde(default)]
    pub location: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDeviceInput {
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub location: PatchField<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default)]
pub struct ListDevicesFilter {
    pub is_active: Option<bool>,
    pub search: Option<String>,
}

pub fn validate_device_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(MIN_DEVICE_NAME_LEN..=MAX_DEVICE_NAME_LEN).contains(&len) {
        return Err(AppError::bad_request_code(
            "INVALID_DEVICE_NAME",
            format!(
                "Nama perangkat harus antara {MIN_DEVICE_NAME_LEN} hingga {MAX_DEVICE_NAME_LEN} karakter"
            ),
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_optional_location(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_DEVICE_LOCATION_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_DEVICE_LOCATION",
            format!("Lokasi perangkat maksimal {MAX_DEVICE_LOCATION_LEN} karakter"),
        ));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn validate_patch_location(raw: PatchField<String>) -> Result<PatchField<String>, AppError> {
    let normalized = raw.normalize();
    if let PatchField::Set(ref val) = normalized
        && val.chars().count() > MAX_DEVICE_LOCATION_LEN
    {
        return Err(AppError::bad_request_code(
            "INVALID_DEVICE_LOCATION",
            format!("Lokasi perangkat maksimal {MAX_DEVICE_LOCATION_LEN} karakter"),
        ));
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_device_name_bounds() {
        assert_eq!(validate_device_name("  AB  ").ok(), Some("AB".to_owned()));
        assert!(validate_device_name("A").is_err());
        assert!(validate_device_name(&"x".repeat(101)).is_err());
    }

    #[test]
    fn validates_optional_and_patch_location() {
        assert_eq!(
            validate_optional_location(Some("  ".to_owned())).ok(),
            Some(None)
        );
        assert!(validate_optional_location(Some("x".repeat(151))).is_err());
        assert_eq!(
            validate_patch_location(PatchField::Set("  ".to_owned())).ok(),
            Some(PatchField::Clear)
        );
        assert!(validate_patch_location(PatchField::Set("x".repeat(151))).is_err());
    }
}
