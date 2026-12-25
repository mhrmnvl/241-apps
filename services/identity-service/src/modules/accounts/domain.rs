use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountAddressDto {
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    #[serde(default = "default_country")]
    pub country: String,
    pub postal_code: String,
}

fn default_country() -> String {
    "Indonesia".to_owned()
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountProfileDto {
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    #[schema(format = Date)]
    pub birth_date: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub address: Option<ProvisionAccountAddressDto>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountDto {
    #[serde(default)]
    pub id: Option<Uuid>,
    pub username: String,
    pub password_hash: String,
    #[serde(default)]
    pub role_code: Option<String>,
    #[serde(default)]
    pub profile: Option<ProvisionAccountProfileDto>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct AccountLookupQuery {
    pub username: Option<String>,
    pub nik: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AccountLookupsDto {
    pub accounts: Vec<AccountLookupQuery>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetAccountActiveDto {
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountProfileDto {
    pub name: Option<String>,
    pub nik: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    pub birth_place: Option<String>,
    #[schema(format = Date)]
    pub birth_date: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AssignAccountRoleDto {
    pub role_code: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordsDto {
    pub user_ids: Vec<Uuid>,
    pub actor_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountProvisionResultResponseDto {
    pub id: String,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AccountLookupResponseDto {
    pub username_taken: bool,
    pub nik_owner_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummaryResponseDto {
    pub id: String,
    pub username: String,
    pub last_login_at: Option<Timestamp>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserPublicResponseDto {
    pub id: String,
    pub username: String,
    pub is_active: bool,
    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountProfileResponseDto {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordEntryDto {
    pub user_id: String,
    pub username: String,
    pub password: String,
}
