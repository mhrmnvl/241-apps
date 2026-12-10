use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::provisioning::PROVISIONING_HEADER;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::{normalize_base_url, parse_data_envelope, parse_upstream_error};

const DEFAULT_CONFLICT_CODE: &str = "ACCOUNT_CONFLICT";
const DEFAULT_CONFLICT_MSG: &str = "Email sudah terdaftar. Silakan masuk.";
const IDENTITY_UNREACHABLE_MSG: &str = "Layanan identitas sedang tidak dapat dihubungi";
const IDENTITY_FAILED_MSG: &str = "Layanan identitas mengembalikan respons gagal";
const IDENTITY_SERVICE_LABEL: &str = "layanan identitas";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionAccountInput {
    pub identifier: String,
    pub password_hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvisionedAccount {
    pub id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountLookupResult {
    pub identifier_taken: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    pub id: Uuid,
    pub identifier: String,
    #[serde(default)]
    pub last_login_at: Option<DateTime<Utc>>,
}

#[async_trait]
pub trait AccountProvisioningPort: Send + Sync {
    async fn provision(
        &self,
        input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError>;
    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError>;
    async fn lookup(&self, identifier: &str) -> Result<AccountLookupResult, AppError>;
    async fn find_summary(&self, user_id: Uuid) -> Result<Option<AccountSummary>, AppError>;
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
            base_url: normalize_base_url(&base_url.into()),
            provisioning_token: provisioning_token.into(),
            timeout,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    async fn send(
        &self,
        req: reqwest::RequestBuilder,
        path: &str,
    ) -> Result<reqwest::Response, AppError> {
        req.header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(path = %path, error = %err, "identity request failed");
                AppError::service_unavailable(IDENTITY_UNREACHABLE_MSG)
            })
    }
}

#[async_trait]
impl AccountProvisioningPort for HttpAccountProvisioning {
    async fn provision(
        &self,
        input: &ProvisionAccountInput,
    ) -> Result<ProvisionedAccount, AppError> {
        let path = "/accounts";
        let resp = self
            .send(self.http.post(self.url(path)).json(input), path)
            .await?;
        if resp.status() == StatusCode::CONFLICT {
            let (code, message) = parse_upstream_error(resp, DEFAULT_CONFLICT_MSG).await;
            return Err(AppError::conflict(
                code.as_deref().unwrap_or(DEFAULT_CONFLICT_CODE),
                message,
            ));
        }
        if !resp.status().is_success() {
            tracing::error!(path = %path, status = resp.status().as_u16(), "identity non-2xx");
            return Err(AppError::service_unavailable(IDENTITY_FAILED_MSG));
        }
        parse_data_envelope(resp, path, IDENTITY_SERVICE_LABEL).await
    }

    async fn deprovision(&self, user_id: Uuid) -> Result<(), AppError> {
        let path = format!("/accounts/{user_id}");
        let resp = self.send(self.http.delete(self.url(&path)), &path).await?;
        if !resp.status().is_success() {
            tracing::error!(path = %path, status = resp.status().as_u16(), "identity delete failed");
            return Err(AppError::service_unavailable(IDENTITY_FAILED_MSG));
        }
        Ok(())
    }

    async fn lookup(&self, identifier: &str) -> Result<AccountLookupResult, AppError> {
        let path = "/accounts/lookup";
        let resp = self
            .send(
                self.http
                    .get(self.url(path))
                    .query(&[("identifier", identifier)]),
                path,
            )
            .await?;
        if !resp.status().is_success() {
            tracing::error!(path = %path, status = resp.status().as_u16(), "identity lookup failed");
            return Err(AppError::service_unavailable(IDENTITY_FAILED_MSG));
        }
        parse_data_envelope(resp, path, IDENTITY_SERVICE_LABEL).await
    }

    async fn find_summary(&self, user_id: Uuid) -> Result<Option<AccountSummary>, AppError> {
        let path = format!("/accounts/{user_id}");
        let resp = self.send(self.http.get(self.url(&path)), &path).await?;
        if resp.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !resp.status().is_success() {
            tracing::error!(path = %path, status = resp.status().as_u16(), "identity summary failed");
            return Err(AppError::service_unavailable(IDENTITY_FAILED_MSG));
        }
        parse_data_envelope(resp, &path, IDENTITY_SERVICE_LABEL).await
    }
}
