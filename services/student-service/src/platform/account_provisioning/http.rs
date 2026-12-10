use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::provisioning::PROVISIONING_HEADER;
use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    AccountLookupInput, AccountLookupResult, AccountProfile, AccountProvisioningPort,
    AccountRecord, PersonAddressInput, ProvisionAccountInput, ProvisionedAccount,
    UpdateAccountProfileInput,
};

const DEFAULT_CONFLICT_CODE: &str = "ACCOUNT_CONFLICT";
const DEFAULT_CONFLICT_MSG: &str =
    "Akun atau profil dengan identifier atau NIK ini sudah terdaftar";
const UPSTREAM_UNREACHABLE_MSG: &str = "Layanan identitas sedang tidak dapat dihubungi";
const UPSTREAM_FAILED_MSG: &str = "Layanan identitas mengembalikan respons gagal";
const UPSTREAM_INVALID_MSG: &str = "Respons layanan identitas tidak valid";

#[derive(Deserialize)]
struct DataEnvelope<T> {
    data: T,
}

#[derive(Deserialize)]
struct ConflictPayload {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: Option<String>,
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
                AppError::service_unavailable(UPSTREAM_UNREACHABLE_MSG)
            })?;
        if forward_conflict && resp.status() == StatusCode::CONFLICT {
            return Err(parse_conflict_error(resp).await);
        }
        if !resp.status().is_success() {
            tracing::error!(
                path = %path,
                status = resp.status().as_u16(),
                "identity provisioning non-2xx"
            );
            return Err(AppError::service_unavailable(UPSTREAM_FAILED_MSG));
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

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|val| !val.trim().is_empty())
}

async fn parse_conflict_error(resp: reqwest::Response) -> AppError {
    let payload = resp
        .bytes()
        .await
        .ok()
        .and_then(|bytes| serde_json::from_slice::<ConflictPayload>(&bytes).ok());
    let code = payload
        .as_ref()
        .and_then(|item| non_empty(item.code.as_deref()))
        .unwrap_or(DEFAULT_CONFLICT_CODE);
    let message = payload
        .as_ref()
        .and_then(|item| non_empty(item.message.as_deref()))
        .unwrap_or(DEFAULT_CONFLICT_MSG);
    AppError::conflict(code, message)
}

async fn parse_data<T: DeserializeOwned>(
    resp: reqwest::Response,
    path: &str,
) -> Result<T, AppError> {
    let bytes = resp.bytes().await.map_err(|err| {
        tracing::error!(path = %path, error = %err, "identity provisioning read body failed");
        AppError::service_unavailable(UPSTREAM_INVALID_MSG)
    })?;
    let parsed: DataEnvelope<T> = serde_json::from_slice(&bytes).map_err(|err| {
        tracing::error!(path = %path, error = %err, "identity provisioning invalid json");
        AppError::service_unavailable(UPSTREAM_INVALID_MSG)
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
        self.send_and_parse(self.http.post(self.url(path)).json(input), path, true)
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

    async fn lookup(&self, input: &AccountLookupInput) -> Result<AccountLookupResult, AppError> {
        let path = "/accounts/lookup";
        let params: Vec<(&str, &str)> = [
            input.identifier.as_deref().map(|v| ("identifier", v)),
            input.nik.as_deref().map(|v| ("nik", v)),
        ]
        .into_iter()
        .flatten()
        .collect();
        self.send_and_parse(self.http.get(self.url(path)).query(&params), path, false)
            .await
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
