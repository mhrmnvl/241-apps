use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use utoipa::{IntoParams, ToSchema};

pub use crate::modules::accounts::domain::UserPublicResponseDto;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserRoleDto {
    pub id: String,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserWithRolesDto {
    pub id: String,
    pub username: String,
    pub name: Option<String>,
    pub roles: Vec<UserRoleDto>,
    pub is_active: bool,
    pub locked_until: Option<Timestamp>,
    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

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
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserDto {
    #[serde(default)]
    pub username: Option<String>,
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

pub fn validate_username(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.len() < 3 || trimmed.len() > 50 {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "username")
            .with("min", 3)
            .with("max", 50));
    }
    Ok(trimmed.to_owned())
}
