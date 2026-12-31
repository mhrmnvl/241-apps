use async_trait::async_trait;
pub use service_clients::identity::IdentityClient as HttpAccountProvisioning;
use service_kit::error::AppError;
use uuid::Uuid;

pub use super::account_types::{
    AccountLookupInput, AccountLookupResult, AccountProfile, AccountProvisioningPort,
    AccountRecord, EMPLOYEE_ROLE_CODE, ProvisionAccountInput, ProvisionAccountProfileInput,
    UpdateAccountProfileInput,
};

#[async_trait]
impl AccountProvisioningPort for HttpAccountProvisioning {
    async fn provision(&self, input: ProvisionAccountInput) -> Result<Uuid, AppError> {
        self.create_account(&input).await
    }

    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        self.remove_account(user_id).await
    }

    async fn take_back(&self, user_id: Uuid) -> Result<(), AppError> {
        self.take_back_account(user_id).await
    }

    async fn set_active(&self, user_id: Uuid, is_active: bool) -> Result<AccountRecord, AppError> {
        let account = self.set_account_active(user_id, is_active).await?;
        Ok(account.into())
    }

    async fn update_profile(
        &self,
        user_id: Uuid,
        input: UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError> {
        self.update_account_profile(user_id, &input)
            .await?
            .try_into()
    }

    async fn lookup(
        &self,
        username: Option<&str>,
        nik: Option<&str>,
    ) -> Result<AccountLookupResult, AppError> {
        self.find_account(username, nik).await
    }

    async fn lookup_many(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError> {
        self.find_accounts(accounts).await
    }
}
