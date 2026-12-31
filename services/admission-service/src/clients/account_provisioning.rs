use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use uuid::Uuid;

pub use service_clients::identity::{
    AccountLookupResult, AccountSummary, IdentityClient as HttpAccountProvisioning,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountInput {
    pub username: String,
    pub password_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_code: Option<String>,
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
    async fn lookup(&self, username: &str) -> Result<AccountLookupResult, AppError>;
    async fn find_summary(&self, user_id: Uuid) -> Result<Option<AccountSummary>, AppError>;
}

#[async_trait]
impl AccountProvisioningPort for HttpAccountProvisioning {
    async fn provision(
        &self,
        input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError> {
        match self.create_account(input).await {
            Ok(id) => Ok(ProvisionedAccount { id }),
            Err(AppError::Conflict(_)) => Err(AppError::conflict("EMAIL_ALREADY_REGISTERED")),
            Err(err) => Err(err),
        }
    }

    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        self.remove_account(user_id).await
    }

    async fn take_back(&self, user_id: Uuid) -> Result<(), AppError> {
        self.take_back_account(user_id).await
    }

    async fn lookup(&self, username: &str) -> Result<AccountLookupResult, AppError> {
        self.find_account(Some(username), None).await
    }

    async fn find_summary(&self, user_id: Uuid) -> Result<Option<AccountSummary>, AppError> {
        self.account(user_id).await
    }
}
