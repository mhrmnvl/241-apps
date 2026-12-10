use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

pub use crate::modules::accounts::domain::UserPublicResponseDto;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ListUsersQuery {
    #[serde(default)]
    pub page: Option<i64>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub role_code: Option<String>,
    #[serde(default)]
    pub search: Option<String>,
}

impl ListUsersQuery {
    pub fn pagination(&self) -> PaginationParams {
        PaginationParams {
            page: self.page,
            limit: self.limit,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserDto {
    pub identifier: String,
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserDto {
    #[serde(default)]
    pub identifier: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserStatsResponseDto {
    pub total: i64,
    pub active: i64,
    pub inactive: i64,
}

pub fn validate_identifier(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.len() < 3 || trimmed.len() > 50 {
        return Err(AppError::bad_request(
            "Identifier must be between 3 and 50 characters",
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_password(raw: &str) -> Result<(), AppError> {
    if raw.len() < 6 || raw.len() > 100 {
        return Err(AppError::bad_request(
            "Password must be between 6 and 100 characters",
        ));
    }
    Ok(())
}
