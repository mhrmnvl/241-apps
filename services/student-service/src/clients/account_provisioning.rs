use async_trait::async_trait;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use service_kit::gender::UserGender;
use utoipa::ToSchema;
use uuid::Uuid;

pub use service_clients::identity::{
    AccountLookupInput, AccountLookupResult, AccountProfile, AccountRecord,
    IdentityClient as HttpAccountProvisioning, UpdateAccountProfileInput,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PersonAddressInput {
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    pub postal_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountProfileInput {
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    pub birth_date: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<PersonAddressInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountInput {
    pub username: String,
    pub password_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProvisionAccountProfileInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionedAccount {
    pub id: Uuid,
}

#[async_trait]
pub trait AccountProvisioningPort: Send + Sync {
    async fn provision(
        &self,
        input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError>;
    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError>;
    async fn take_back(&self, user_id: Uuid) -> Result<(), AppError>;
    async fn set_active(&self, user_id: Uuid, is_active: bool) -> Result<AccountRecord, AppError>;
    async fn update_profile(
        &self,
        user_id: Uuid,
        data: &UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError>;
    async fn lookup(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError>;
    async fn assign_role(&self, user_id: Uuid, role_code: &str) -> Result<(), AppError>;
    async fn record_address(
        &self,
        user_id: Uuid,
        address: &PersonAddressInput,
    ) -> Result<(), AppError>;
}

#[async_trait]
impl AccountProvisioningPort for HttpAccountProvisioning {
    async fn provision(
        &self,
        input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError> {
        let id = self.create_account(input).await?;
        Ok(ProvisionedAccount { id })
    }

    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        self.remove_account(user_id).await
    }

    async fn take_back(&self, user_id: Uuid) -> Result<(), AppError> {
        self.take_back_account(user_id).await
    }

    async fn set_active(&self, user_id: Uuid, is_active: bool) -> Result<AccountRecord, AppError> {
        self.set_account_active(user_id, is_active).await
    }

    async fn update_profile(
        &self,
        user_id: Uuid,
        data: &UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError> {
        self.update_account_profile(user_id, data).await
    }

    async fn lookup(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError> {
        self.find_accounts(accounts).await
    }

    async fn assign_role(&self, user_id: Uuid, role_code: &str) -> Result<(), AppError> {
        Self::assign_role(self, user_id, role_code).await
    }

    async fn record_address(
        &self,
        user_id: Uuid,
        address: &PersonAddressInput,
    ) -> Result<(), AppError> {
        Self::record_address(self, user_id, address).await
    }
}
