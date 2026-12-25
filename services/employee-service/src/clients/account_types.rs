use async_trait::async_trait;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use service_clients::identity;
pub use service_clients::identity::{
    AccountLookupInput, AccountLookupResult, UpdateAccountProfileInput,
};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::date::require_date;

pub const EMPLOYEE_ROLE_CODE: &str = "EMPLOYEE";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountProfileInput {
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    #[serde(deserialize_with = "crate::clients::deserialize_flexible_date")]
    pub birth_date: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountInput {
    pub username: String,
    pub password_hash: String,
    pub role_code: String,
    pub profile: ProvisionAccountProfileInput,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountRecord {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
}

impl From<identity::AccountRecord> for AccountRecord {
    fn from(account: identity::AccountRecord) -> Self {
        Self {
            id: account.id,
            username: account.username,
            is_active: account.is_active,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountProfile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    #[serde(deserialize_with = "crate::clients::deserialize_flexible_date")]
    pub birth_date: Date,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
}

impl TryFrom<identity::AccountProfile> for AccountProfile {
    type Error = AppError;

    fn try_from(profile: identity::AccountProfile) -> Result<Self, Self::Error> {
        let birth_date = require_date(&profile.birth_date).map_err(|_| {
            tracing::error!("identity answered an unreadable birth date");
            AppError::service_unavailable("IDENTITY_UNAVAILABLE")
        })?;
        Ok(Self {
            id: profile.id,
            user_id: profile.user_id,
            name: profile.name,
            nik: profile.nik,
            gender: profile.gender,
            birth_place: profile.birth_place,
            birth_date,
            email: profile.email,
            phone: profile.phone,
        })
    }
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
        username: Option<&str>,
        nik: Option<&str>,
    ) -> Result<AccountLookupResult, AppError>;
    async fn lookup_many(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError>;
}
