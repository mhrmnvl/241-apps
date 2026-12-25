use std::time::Duration;

use reqwest::{Method, RequestBuilder, StatusCode};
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
#[serde(bound = "T: DeserializeOwned")]
pub struct DataEnvelope<T> {
    #[serde(deserialize_with = "T::deserialize")]
    pub data: T,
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

    #[must_use]
    pub fn with_timeout(&self, timeout: Duration) -> Self {
        Self {
            timeout,
            ..self.clone()
        }
    }

    pub fn request(&self, method: Method, base_url: &str, path: &str) -> RequestBuilder {
        self.http
            .request(method, full_url(base_url, path))
            .header(PROVISIONING_HEADER, &self.provisioning_token)
            .timeout(self.timeout)
    }

    pub fn request_as(
        &self,
        bearer: &str,
        method: Method,
        base_url: &str,
        path: &str,
    ) -> RequestBuilder {
        self.http
            .request(method, full_url(base_url, path))
            .bearer_auth(bearer)
            .timeout(self.timeout)
    }

    pub async fn get_data<T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
    ) -> Result<T, AppError> {
        let envelope: DataEnvelope<T> = self.get_json(base_url, path).await?;
        Ok(envelope.data)
    }

    pub async fn get_optional<T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
    ) -> Result<Option<T>, AppError> {
        let resp = send(self.request(Method::GET, base_url, path), path).await?;
        if resp.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let envelope: DataEnvelope<T> = parse_json(resp, path).await?;
        Ok(Some(envelope.data))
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
        parse_json(
            send(self.request(Method::GET, base_url, path), path).await?,
            path,
        )
        .await
    }

    pub async fn post_data<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        base_url: &str,
        path: &str,
        body: &B,
    ) -> Result<T, AppError> {
        let request = self.request(Method::POST, base_url, path).json(body);
        let envelope: DataEnvelope<T> = parse_json(send(request, path).await?, path).await?;
        Ok(envelope.data)
    }
}

fn full_url(base_url: &str, path: &str) -> String {
    format!("{}{path}", base_url.trim_end_matches('/'))
}

fn without_query(path: &str) -> &str {
    path.split_once('?').map_or(path, |(path, _)| path)
}

async fn send(request: RequestBuilder, path: &str) -> Result<reqwest::Response, AppError> {
    request.send().await.map_err(|err| {
        tracing::error!(path = without_query(path), error = %err.without_url(), "service unreachable");
        AppError::service_unavailable("UPSTREAM_UNREACHABLE")
    })
}

async fn parse_json<T: DeserializeOwned>(
    resp: reqwest::Response,
    path: &str,
) -> Result<T, AppError> {
    let path = without_query(path);
    if !resp.status().is_success() {
        tracing::error!(
            path,
            status = resp.status().as_u16(),
            "service answered an error"
        );
        return Err(AppError::service_unavailable("UPSTREAM_FAILED"));
    }
    resp.json().await.map_err(|err| {
        tracing::error!(path, error = %err.without_url(), "service answered unreadable data");
        AppError::service_unavailable("UPSTREAM_UNREADABLE")
    })
}
