use std::time::Duration;

use async_trait::async_trait;
use http::StatusCode;
use platform_core::error::{AppError, Refusal};
use platform_core::provisioning::{
    MAX_ACCOUNT_LOOKUPS, NewAccount, PROVISIONING_HEADER, make_account_once,
};
use platform_core::service_client::read_refusal;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

pub use super::account_types::{
    AccountLookupInput, AccountLookupResult, AccountProfile, AccountProvisioningPort,
    AccountRecord, EMPLOYEE_ROLE_CODE, ProvisionAccountInput, ProvisionAccountProfileInput,
    UpdateAccountProfileInput,
};

#[derive(Deserialize)]
struct DataEnvelope<T> {
    data: T,
}

#[derive(Deserialize)]
struct CreatedAccount {
    id: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetActiveBody {
    is_active: bool,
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
        base_url: impl Into<String>,
        provisioning_token: impl Into<String>,
        timeout: Duration,
    ) -> Self {
        Self {
            http,
            base_url: base_url.into().trim_end_matches('/').to_owned(),
            provisioning_token: provisioning_token.into(),
            timeout,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn send_request(
        &self,
        req: reqwest::RequestBuilder,
        url: &str,
    ) -> Result<reqwest::Response, AppError> {
        req.header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(url = %url, error = %err, "identity provisioning request failed");
                AppError::service_unavailable("IDENTITY_UNAVAILABLE")
            })
    }
}

async fn parse_data<T: DeserializeOwned>(
    resp: reqwest::Response,
    url: &str,
    forward_conflict: bool,
) -> Result<T, AppError> {
    if forward_conflict && resp.status() == StatusCode::CONFLICT {
        let refusal = read_refusal(resp)
            .await
            .unwrap_or_else(|| Refusal::new("ACCOUNT_CONFLICT"));
        return Err(AppError::Conflict(refusal));
    }
    if !resp.status().is_success() {
        tracing::error!(url = %url, status = resp.status().as_u16(), "identity provisioning non-2xx");
        return Err(AppError::service_unavailable("IDENTITY_UNAVAILABLE"));
    }
    let parsed: DataEnvelope<T> = resp.json().await.map_err(|err| {
        tracing::error!(url = %url, error = %err, "identity provisioning invalid json");
        AppError::service_unavailable("IDENTITY_UNAVAILABLE")
    })?;
    Ok(parsed.data)
}

#[async_trait]
impl AccountProvisioningPort for HttpAccountProvisioning {
    async fn provision(&self, input: ProvisionAccountInput) -> Result<Uuid, AppError> {
        let url = self.url("/accounts");
        let created: CreatedAccount = make_account_once(async |id| {
            let req = self.http.post(&url).json(&NewAccount { id, input: &input });
            parse_data(self.send_request(req, &url).await?, &url, true).await
        })
        .await?;
        Ok(created.id)
    }

    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        let url = self.url(&format!("/accounts/{user_id}"));
        let resp = self.send_request(self.http.delete(&url), &url).await?;
        if resp.status().is_success() || resp.status() == StatusCode::NOT_FOUND {
            return Ok(());
        }
        tracing::error!(
            url = %url,
            status = resp.status().as_u16(),
            "identity deprovision non-2xx"
        );
        Err(AppError::service_unavailable("IDENTITY_UNAVAILABLE"))
    }

    async fn set_active(&self, user_id: Uuid, is_active: bool) -> Result<AccountRecord, AppError> {
        let url = self.url(&format!("/accounts/{user_id}"));
        let req = self.http.patch(&url).json(&SetActiveBody { is_active });
        let resp = self.send_request(req, &url).await?;
        parse_data(resp, &url, false).await
    }

    async fn update_profile(
        &self,
        user_id: Uuid,
        input: UpdateAccountProfileInput,
    ) -> Result<AccountProfile, AppError> {
        let url = self.url(&format!("/accounts/{user_id}/profile"));
        let req = self.http.patch(&url).json(&input);
        let resp = self.send_request(req, &url).await?;
        parse_data(resp, &url, true).await
    }

    async fn lookup(
        &self,
        username: Option<&str>,
        nik: Option<&str>,
    ) -> Result<AccountLookupResult, AppError> {
        let mut query: Vec<(&str, &str)> = Vec::with_capacity(2);
        if let Some(value) = username.map(str::trim).filter(|s| !s.is_empty()) {
            query.push(("username", value));
        }
        if let Some(value) = nik.map(str::trim).filter(|s| !s.is_empty()) {
            query.push(("nik", value));
        }
        if query.is_empty() {
            return Ok(AccountLookupResult::default());
        }
        let url = self.url("/accounts/lookup");
        let req = self.http.get(&url).query(&query);
        let resp = self.send_request(req, &url).await?;
        parse_data(resp, &url, false).await
    }

    async fn lookup_many(
        &self,
        accounts: &[AccountLookupInput],
    ) -> Result<Vec<AccountLookupResult>, AppError> {
        let url = self.url("/accounts/lookups");
        let mut found: Vec<AccountLookupResult> = Vec::with_capacity(accounts.len());
        for chunk in accounts.chunks(MAX_ACCOUNT_LOOKUPS) {
            let req = self.http.post(&url).json(&json!({ "accounts": chunk }));
            let resp = self.send_request(req, &url).await?;
            let answers: Vec<_> = parse_data(resp, &url, false).await?;
            found.extend(answers);
        }
        if found.len() == accounts.len() {
            return Ok(found);
        }
        tracing::error!(url = %url, "identity answered another number of accounts");
        Err(AppError::service_unavailable("IDENTITY_UNAVAILABLE"))
    }
}
