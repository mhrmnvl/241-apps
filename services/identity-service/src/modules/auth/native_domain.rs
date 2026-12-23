use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NativeLoginDto {
    pub login: String,
    pub password: String,
    pub device_id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NativeRefreshDto {
    pub refresh_token: String,
    pub device_id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NativeLogoutDto {
    pub refresh_token: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NativeUserDto {
    pub id: String,
    pub name: String,
    #[serde(rename = "roles")]
    pub role_codes: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NativeAuthResponseDto {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: i64,
    pub user: NativeUserDto,
}

pub fn native_user_agent(device_id: &str) -> String {
    format!("native:{}", device_id.trim())
}

pub fn validate_device_id(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 100 {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "deviceId")
            .with("min", 1)
            .with("max", 100));
    }
    Ok(trimmed.to_owned())
}
