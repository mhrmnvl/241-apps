use async_trait::async_trait;
use chrono::NaiveDate;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub const EMPLOYEE_ROLE_CODE: &str = "EMPLOYEE";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountProfileInput {
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    #[serde(deserialize_with = "crate::platform::deserialize_flexible_date")]
    pub birth_date: NaiveDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountInput {
    pub identifier: String,
    pub password_hash: String,
    pub role_code: String,
    pub profile: ProvisionAccountProfileInput,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountProfileInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nik: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_place: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountRecord {
    pub id: Uuid,
    pub identifier: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountProfile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    #[serde(deserialize_with = "crate::platform::deserialize_flexible_date")]
    pub birth_date: NaiveDate,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountLookupResult {
    pub identifier_taken: bool,
    #[serde(default)]
    pub nik_owner_id: Option<Uuid>,
}

#[async_trait]
pub trait AccountProvisioningPort: Send + Sync {
    async fn provision(&self, input: ProvisionAccountInput) -> Result<Uuid, AppError>;
    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError>;
    async fn set_active(&self, user_id: Uuid, is_active: bool) -> Result<AccountRecord, AppError>;
    async fn update_profile(
        &self,
        user_id: Uuid,
        input: UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError>;
    async fn lookup(
        &self,
        identifier: Option<&str>,
        nik: Option<&str>,
    ) -> Result<AccountLookupResult, AppError>;
}
