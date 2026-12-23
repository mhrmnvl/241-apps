use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::error::{AppError, Refusal};
use crate::pagination::MAX_PAGE_LIMIT;
use crate::provisioning::PROVISIONING_HEADER;
use crate::response::{PaginatedResponse, PaginationMeta};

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

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Page<T> {
    pub data: Vec<T>,
    pub meta: PaginationMeta,
}

impl<T> From<Page<T>> for PaginatedResponse<T> {
    fn from(found: Page<T>) -> Self {
        let PaginationMeta { total, page, limit } = found.meta;
        Self::new(found.data, total, page, limit)
    }
}

#[derive(serde::Deserialize)]
struct RefusalBody {
    code: String,
    data: Option<Map<String, Value>>,
}

pub async fn read_refusal(resp: reqwest::Response) -> Option<Refusal> {
    let body: RefusalBody = resp.json().await.ok()?;
    let code = body.code.trim();
    (!code.is_empty()).then(|| Refusal {
        data: body.data.unwrap_or_default(),
        ..Refusal::new(code)
    })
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
        let envelope: DataEnvelope<T> = self.get_json(base_url, path).await?;
        Ok(envelope.data)
    }

    pub async fn get_page<T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
        page: i64,
        limit: i64,
    ) -> Result<Page<T>, AppError> {
        let separator = if path.contains('?') { '&' } else { '?' };
        let path = format!("{path}{separator}page={page}&limit={limit}");
        self.get_json(base_url, &path).await
    }

    pub async fn get_all<T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
    ) -> Result<Vec<T>, AppError> {
        let mut rows = Vec::new();
        for page in 1.. {
            let next = self.get_page(base_url, path, page, MAX_PAGE_LIMIT).await?;
            let fetched = next.data.len();
            rows.extend(next.data);
            if fetched == 0 || page.saturating_mul(MAX_PAGE_LIMIT) >= next.meta.total {
                break;
            }
        }
        Ok(rows)
    }

    async fn get_json<T: DeserializeOwned>(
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
                AppError::service_unavailable("UPSTREAM_UNREACHABLE")
            })?;
        parse_json(resp, &url).await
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
                AppError::service_unavailable("UPSTREAM_UNREACHABLE")
            })?;
        let envelope: DataEnvelope<T> = parse_json(resp, &url).await?;
        Ok(envelope.data)
    }
}

async fn parse_json<T: DeserializeOwned>(
    resp: reqwest::Response,
    url: &str,
) -> Result<T, AppError> {
    if !resp.status().is_success() {
        tracing::error!(url = %url, status = resp.status().as_u16(), "upstream non-2xx");
        return Err(AppError::service_unavailable("UPSTREAM_FAILED"));
    }
    resp.json().await.map_err(|err| {
        tracing::error!(url = %url, error = %err, "upstream invalid json");
        AppError::service_unavailable("UPSTREAM_UNREADABLE")
    })
}
