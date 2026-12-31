use reqwest::{Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use service_kit::error::AppError;
use service_kit::provisioning::{MAX_ACCOUNT_LOOKUPS, NewAccount, make_account_once};
use uuid::Uuid;

use super::{
    AccountLookupInput, AccountLookupResult, AccountProfile, AccountRecord, AccountSummary,
    IdentityClient, IssuedCredential, UpdateAccountProfileInput,
};
use crate::fetch_in_batches;
use crate::provider::{Codes, with_query};

const CODES: Codes = Codes {
    unavailable: "IDENTITY_UNAVAILABLE",
    refused: "ACCOUNT_CONFLICT",
};
const PASSWORD_RESET_BATCH: usize = 25;

#[derive(Deserialize)]
struct Created {
    id: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NewAddress<'a, T> {
    user_id: Uuid,
    #[serde(flatten)]
    address: &'a T,
}

impl IdentityClient {
    async fn write<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> Result<T, AppError> {
        let request = self.provider.request(method, path).json(body);
        let response = CODES.send(request, path).await?;
        let accepted = CODES
            .accept(response, path, &[StatusCode::CONFLICT])
            .await?;
        CODES.read(accepted, path).await
    }

    async fn write_only<B: Serialize + Sync>(&self, path: &str, body: &B) -> Result<(), AppError> {
        let request = self.provider.request(Method::POST, path).json(body);
        let response = CODES.send(request, path).await?;
        CODES.accept(response, path, &[]).await?;
        Ok(())
    }

    pub async fn create_account<T: Serialize + Sync>(&self, input: &T) -> Result<Uuid, AppError> {
        let created: Created = make_account_once(async |id| {
            let account = NewAccount { id, input };
            self.write(Method::POST, "/accounts", &account).await
        })
        .await?;
        Ok(created.id)
    }

    pub async fn remove_account(&self, user_id: Uuid) -> Result<(), AppError> {
        let path = format!("/accounts/{user_id}");
        let request = self.provider.request(Method::DELETE, &path);
        let response = CODES.send(request, &path).await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(());
        }
        CODES.accept(response, &path, &[]).await?;
        Ok(())
    }

    pub async fn take_back_account(&self, user_id: Uuid) -> Result<(), AppError> {
        let path = format!("/accounts/{user_id}/take-back");
        let request = self.provider.request(Method::DELETE, &path);
        let response = CODES.send(request, &path).await?;
        CODES.accept(response, &path, &[]).await?;
        Ok(())
    }

    pub async fn set_account_active(
        &self,
        user_id: Uuid,
        is_active: bool,
    ) -> Result<AccountRecord, AppError> {
        let path = format!("/accounts/{user_id}");
        self.write(Method::PATCH, &path, &json!({ "isActive": is_active }))
            .await
    }

    pub async fn update_account_profile(
        &self,
        user_id: Uuid,
        input: &UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError> {
        let path = format!("/accounts/{user_id}/profile");
        self.write(Method::PATCH, &path, input).await
    }

    pub async fn assign_role(&self, user_id: Uuid, role_code: &str) -> Result<(), AppError> {
        let path = format!("/accounts/{user_id}/roles");
        self.write_only(&path, &json!({ "roleCode": role_code }))
            .await
    }

    pub async fn record_address<T: Serialize + Sync>(
        &self,
        user_id: Uuid,
        address: &T,
    ) -> Result<(), AppError> {
        self.write_only("/addresses", &NewAddress { user_id, address })
            .await
    }

    pub async fn account(&self, user_id: Uuid) -> Result<Option<AccountSummary>, AppError> {
        self.provider
            .get_optional(&format!("/accounts/{user_id}"))
            .await
    }

    pub async fn find_account(
        &self,
        username: Option<&str>,
        nik: Option<&str>,
    ) -> Result<AccountLookupResult, AppError> {
        let given = |value: Option<&str>| {
            let value = value.map(str::trim)?;
            (!value.is_empty()).then(|| value.to_owned())
        };
        let (username, nik) = (given(username), given(nik));
        if username.is_none() && nik.is_none() {
            return Ok(AccountLookupResult::default());
        }
        let path = with_query("/accounts/lookup", &[("username", username), ("nik", nik)]);
        self.provider.get(&path).await
    }

    pub async fn find_accounts(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError> {
        let mut found = Vec::with_capacity(accounts.len());
        for chunk in accounts.chunks(MAX_ACCOUNT_LOOKUPS) {
            let answers: Vec<AccountLookupResult> = self
                .provider
                .post_nested("/accounts/lookups", json!({ "accounts": chunk }))
                .await?;
            if answers.len() != chunk.len() {
                tracing::error!("identity answered another number of accounts");
                return Err(AppError::service_unavailable("IDENTITY_UNAVAILABLE"));
            }
            found.extend(answers);
        }
        Ok(found)
    }

    pub async fn reset_passwords(
        &self,
        user_ids: &[Uuid],
        actor_id: Uuid,
    ) -> Result<Vec<IssuedCredential>, AppError> {
        fetch_in_batches(user_ids, PASSWORD_RESET_BATCH, |user_ids| {
            self.provider.post_bulk(
                "/accounts/passwords/reset",
                json!({ "userIds": user_ids, "actorId": actor_id }),
            )
        })
        .await
    }
}
