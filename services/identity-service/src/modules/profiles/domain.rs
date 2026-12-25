use std::str::FromStr;

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::gender::UserGender;
use platform_core::patch::PatchField;
use platform_core::time::parse_flexible_date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileRefItemDto {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileAvatarFileDto {
    pub id: String,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileWithAvatarResponseDto {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub is_active: bool,
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
    #[schema(value_type = Option<MaritalStatus>)]
    pub marital_status: Option<String>,
    pub no_kk: Option<String>,
    pub npwp: Option<String>,
    pub religion: Option<ProfileRefItemDto>,
    pub blood_type: Option<ProfileRefItemDto>,
    pub avatar_file: Option<ProfileAvatarFileDto>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileDto {
    pub name: Option<String>,
    pub nik: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    pub birth_place: Option<String>,
    #[schema(format = Date)]
    pub birth_date: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub email: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub phone: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub religion_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub blood_type_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<MaritalStatus>)]
    pub marital_status: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub no_kk: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub npwp: PatchField<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BatchProfileLookupDto {
    pub user_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProfileNameResponseDto {
    pub user_id: Uuid,
    pub username: String,
    pub name: String,
    pub is_active: bool,
    pub avatar_storage_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummaryResponseDto {
    pub user_id: String,
    pub username: String,
    pub is_active: bool,
    pub name: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub nik: String,
    pub avatar_storage_key: Option<String>,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub religion_name: Option<String>,
}

pub fn require_date(raw: &str) -> Result<Date, AppError> {
    parse_flexible_date(raw)
        .ok_or_else(|| AppError::bad_request("FIELD_INVALID").with("field", "birthDate"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ToSchema)]
#[schema(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaritalStatus {
    Single,
    Married,
    Divorced,
    Widowed,
}

impl MaritalStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Single => "SINGLE",
            Self::Married => "MARRIED",
            Self::Divorced => "DIVORCED",
            Self::Widowed => "WIDOWED",
        }
    }
}

impl FromStr for MaritalStatus {
    type Err = AppError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "SINGLE" => Ok(Self::Single),
            "MARRIED" => Ok(Self::Married),
            "DIVORCED" => Ok(Self::Divorced),
            "WIDOWED" => Ok(Self::Widowed),
            _ => Err(AppError::bad_request("FIELD_INVALID").with("field", "maritalStatus")),
        }
    }
}
