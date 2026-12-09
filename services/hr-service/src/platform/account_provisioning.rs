use std::time::Duration;

use async_trait::async_trait;
use http::StatusCode;
use platform_core::error::AppError;
use platform_core::provisioning::PROVISIONING_HEADER;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use super::account_types::{
    AccountLookupResult, AccountProfile, AccountProvisioningPort, AccountRecord,
    EMPLOYEE_ROLE_CODE, ProvisionAccountInput, ProvisionAccountProfileInput,
    UpdateAccountProfileInput,
};

const DEFAULT_CONFLICT_CODE: &str = "ACCOUNT_CONFLICT";
const DEFAULT_CONFLICT_MESSAGE: &str =
    "Akun atau profil dengan identifier atau NIK tersebut sudah terdaftar";
const UPSTREAM_UNAVAILABLE_MESSAGE: &str = "Layanan identitas sedang tidak dapat dihubungi";
const UPSTREAM_FAILED_MESSAGE: &str = "Layanan identitas gagal memproses permintaan akun";
const UPSTREAM_INVALID_MESSAGE: &str = "Respons layanan identitas tidak valid";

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

#[derive(Deserialize)]
struct UpstreamErrorBody {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: Option<String>,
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
                AppError::service_unavailable(UPSTREAM_UNAVAILABLE_MESSAGE)
            })
    }
}

async fn parse_conflict(resp: reqwest::Response) -> AppError {
    let body = resp.json::<UpstreamErrorBody>().await.ok();
    let code = body
        .as_ref()
        .and_then(|item| item.code.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_CONFLICT_CODE)
        .to_owned();
    let message = body
        .as_ref()
        .and_then(|item| item.message.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_CONFLICT_MESSAGE)
        .to_owned();
    AppError::conflict(code, message)
}

async fn parse_data<T: DeserializeOwned>(
    resp: reqwest::Response,
    url: &str,
    forward_conflict: bool,
) -> Result<T, AppError> {
    if forward_conflict && resp.status() == StatusCode::CONFLICT {
        return Err(parse_conflict(resp).await);
    }
    if !resp.status().is_success() {
        tracing::error!(url = %url, status = resp.status().as_u16(), "identity provisioning non-2xx");
        return Err(AppError::service_unavailable(UPSTREAM_FAILED_MESSAGE));
    }
    let parsed: DataEnvelope<T> = resp.json().await.map_err(|err| {
        tracing::error!(url = %url, error = %err, "identity provisioning invalid json");
        AppError::service_unavailable(UPSTREAM_INVALID_MESSAGE)
    })?;
    Ok(parsed.data)
}

#[async_trait]
impl AccountProvisioningPort for HttpAccountProvisioning {
    async fn provision(&self, input: ProvisionAccountInput) -> Result<Uuid, AppError> {
        let url = self.url("/accounts");
        let resp = self
            .send_request(self.http.post(&url).json(&input), &url)
            .await?;
        let created: CreatedAccount = parse_data(resp, &url, true).await?;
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
        Err(AppError::service_unavailable(UPSTREAM_FAILED_MESSAGE))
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
        identifier: Option<&str>,
        nik: Option<&str>,
    ) -> Result<AccountLookupResult, AppError> {
        let mut query: Vec<(&str, &str)> = Vec::with_capacity(2);
        if let Some(value) = identifier.map(str::trim).filter(|s| !s.is_empty()) {
            query.push(("identifier", value));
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
}
