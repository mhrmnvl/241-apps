use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::{AppError, Refusal};
use platform_core::provisioning::{
    MAX_ACCOUNT_LOOKUPS, NewAccount, PROVISIONING_HEADER, make_account_once,
};
use platform_core::service_client::read_refusal;
use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    AccountLookupInput, AccountLookupResult, AccountProfile, AccountProvisioningPort,
    AccountRecord, PersonAddressInput, ProvisionAccountInput, ProvisionedAccount,
    UpdateAccountProfileInput,
};

#[derive(Deserialize)]
struct DataEnvelope<T> {
    data: T,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordAddressBody<'a> {
    user_id: Uuid,
    #[serde(flatten)]
    address: &'a PersonAddressInput,
}

pub struct HttpAccountProvisioning {
    http: reqwest::Client,
    base_url: String,
    provisioning_token: String,
    timeout: Duration,
}

impl HttpAccountProvisioning {
    pub fn new(
        http: reqwest::Client,
        base_url: &str,
        provisioning_token: String,
        timeout: Duration,
    ) -> Self {
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_owned(),
            provisioning_token,
            timeout,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    async fn send_request(
        &self,
        req: reqwest::RequestBuilder,
        path: &str,
        forward_conflict: bool,
    ) -> Result<reqwest::Response, AppError> {
        let resp = req
            .header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(path = %path, error = %err, "identity provisioning request failed");
                AppError::service_unavailable("IDENTITY_UNAVAILABLE")
            })?;
        if forward_conflict && resp.status() == StatusCode::CONFLICT {
            let refusal = read_refusal(resp)
                .await
                .unwrap_or_else(|| Refusal::new("ACCOUNT_CONFLICT"));
            return Err(AppError::Conflict(refusal));
        }
        if !resp.status().is_success() {
            tracing::error!(
                path = %path,
                status = resp.status().as_u16(),
                "identity provisioning non-2xx"
            );
            return Err(AppError::service_unavailable("IDENTITY_UNAVAILABLE"));
        }
        Ok(resp)
    }

    async fn send_and_parse<T: DeserializeOwned>(
        &self,
        req: reqwest::RequestBuilder,
        path: &str,
        forward_conflict: bool,
    ) -> Result<T, AppError> {
        let resp = self.send_request(req, path, forward_conflict).await?;
        parse_data(resp, path).await
    }
}

async fn parse_data<T: DeserializeOwned>(
    resp: reqwest::Response,
    path: &str,
) -> Result<T, AppError> {
    let bytes = resp.bytes().await.map_err(|err| {
        tracing::error!(path = %path, error = %err, "identity provisioning read body failed");
        AppError::service_unavailable("IDENTITY_UNAVAILABLE")
    })?;
    let parsed: DataEnvelope<T> = serde_json::from_slice(&bytes).map_err(|err| {
        tracing::error!(path = %path, error = %err, "identity provisioning invalid json");
        AppError::service_unavailable("IDENTITY_UNAVAILABLE")
    })?;
    Ok(parsed.data)
}

#[async_trait]
impl AccountProvisioningPort for HttpAccountProvisioning {
    async fn provision(
        &self,
        input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError> {
        let path = "/accounts";
        make_account_once(|id| {
            let req = self.http.post(self.url(path));
            self.send_and_parse(req.json(&NewAccount { id, input }), path, true)
        })
        .await
    }

    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        let path = format!("/accounts/{user_id}");
        self.send_request(self.http.delete(self.url(&path)), &path, false)
            .await?;
        Ok(())
    }

    async fn set_active(&self, user_id: Uuid, is_active: bool) -> Result<AccountRecord, AppError> {
        let path = format!("/accounts/{user_id}");
        let req = self
            .http
            .patch(self.url(&path))
            .json(&serde_json::json!({ "isActive": is_active }));
        self.send_and_parse(req, &path, false).await
    }

    async fn update_profile(
        &self,
        user_id: Uuid,
        data: &UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError> {
        let path = format!("/accounts/{user_id}/profile");
        self.send_and_parse(self.http.patch(self.url(&path)).json(data), &path, true)
            .await
    }

    async fn lookup(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError> {
        let path = "/accounts/lookups";
        let mut found = Vec::with_capacity(accounts.len());
        for chunk in accounts.chunks(MAX_ACCOUNT_LOOKUPS) {
            let body = serde_json::json!({ "accounts": chunk });
            let req = self.http.post(self.url(path)).json(&body);
            let answers: Vec<AccountLookupResult> = self.send_and_parse(req, path, false).await?;
            if answers.len() != chunk.len() {
                tracing::error!(path = %path, "identity answered another number of accounts");
                return Err(AppError::service_unavailable("IDENTITY_UNAVAILABLE"));
            }
            found.extend(answers);
        }
        Ok(found)
    }

    async fn assign_role(&self, user_id: Uuid, role_code: &str) -> Result<(), AppError> {
        let path = format!("/accounts/{user_id}/roles");
        let req = self
            .http
            .post(self.url(&path))
            .json(&serde_json::json!({ "roleCode": role_code }));
        self.send_request(req, &path, false).await?;
        Ok(())
    }

    async fn record_address(
        &self,
        user_id: Uuid,
        address: &PersonAddressInput,
    ) -> Result<(), AppError> {
        let path = "/addresses";
        let req = self
            .http
            .post(self.url(path))
            .json(&RecordAddressBody { user_id, address });
        self.send_request(req, path, false).await?;
        Ok(())
    }
}
