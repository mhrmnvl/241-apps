use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::AppError;
use crate::provisioning::PROVISIONING_HEADER;

#[derive(Clone)]
pub struct ServiceClient {
    http: reqwest::Client,
    provisioning_token: String,
    timeout: Duration,
}

#[derive(serde::Deserialize)]
struct DataEnvelope<T> {
    data: T,
}

impl ServiceClient {
    pub fn build_http_client() -> Result<reqwest::Client, reqwest::Error> {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .pool_max_idle_per_host(4)
            .build()
    }

    pub fn new(http: reqwest::Client, provisioning_token: String, timeout: Duration) -> Self {
        Self {
            http,
            provisioning_token,
            timeout,
        }
    }

    pub async fn get_data<T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
    ) -> Result<T, AppError> {
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        let resp = self
            .http
            .get(&url)
            .header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(url = %url, error = %err, "upstream GET failed");
                AppError::service_unavailable("Layanan terkait sedang tidak dapat dihubungi")
            })?;
        parse_envelope(resp, &url).await
    }

    pub async fn post_data<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
        body: &B,
    ) -> Result<T, AppError> {
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        let resp = self
            .http
            .post(&url)
            .header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
            .json(body)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(url = %url, error = %err, "upstream POST failed");
                AppError::service_unavailable("Layanan terkait sedang tidak dapat dihubungi")
            })?;
        parse_envelope(resp, &url).await
    }
}

async fn parse_envelope<T: DeserializeOwned>(
    resp: reqwest::Response,
    url: &str,
) -> Result<T, AppError> {
    if !resp.status().is_success() {
        tracing::error!(url = %url, status = resp.status().as_u16(), "upstream non-2xx");
        return Err(AppError::service_unavailable(
            "Layanan terkait mengembalikan respons gagal",
        ));
    }
    let parsed: DataEnvelope<T> = resp.json().await.map_err(|err| {
        tracing::error!(url = %url, error = %err, "upstream invalid json");
        AppError::service_unavailable("Respons layanan terkait tidak valid")
    })?;
    Ok(parsed.data)
}
