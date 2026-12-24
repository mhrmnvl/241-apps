use platform_core::error::{AppError, Refusal};
use platform_core::service_client::{Page, ServiceClient, read_refusal};
use platform_core::text::uri_encode;
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{BULK_TIMEOUT, MAX_BATCH_IDS, NESTED_READ_TIMEOUT, READ_TIMEOUT, fetch_in_batches};

#[derive(Serialize)]
struct Ids {
    ids: Vec<Uuid>,
}

#[derive(Deserialize)]
struct Count {
    count: i64,
}

#[derive(Deserialize)]
struct Envelope<T> {
    data: T,
}

pub(crate) struct Provider {
    client: ServiceClient,
    base_url: String,
}

impl Provider {
    pub(crate) fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into(),
        }
    }

    pub(crate) async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, AppError> {
        let client = self.client.with_timeout(READ_TIMEOUT);
        client.get_data(&self.base_url, path).await
    }

    pub(crate) async fn get_optional<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<Option<T>, AppError> {
        let client = self.client.with_timeout(READ_TIMEOUT);
        client.get_optional(&self.base_url, path).await
    }

    pub(crate) async fn get_nested<T: DeserializeOwned>(&self, path: &str) -> Result<T, AppError> {
        let client = self.client.with_timeout(NESTED_READ_TIMEOUT);
        client.get_data(&self.base_url, path).await
    }

    pub(crate) async fn page<T: DeserializeOwned>(
        &self,
        path: &str,
        page: i64,
        limit: i64,
    ) -> Result<Page<T>, AppError> {
        let client = self.client.with_timeout(NESTED_READ_TIMEOUT);
        client.get_page(&self.base_url, path, page, limit).await
    }

    pub(crate) async fn all_pages<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<Vec<T>, AppError> {
        let client = self.client.with_timeout(NESTED_READ_TIMEOUT);
        client.get_all(&self.base_url, path).await
    }

    pub(crate) async fn count(&self, path: &str) -> Result<i64, AppError> {
        let found: Count = self.get(path).await?;
        Ok(found.count)
    }

    pub(crate) async fn post<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        path: &str,
        body: B,
    ) -> Result<T, AppError> {
        let client = self.client.with_timeout(READ_TIMEOUT);
        client.post_data(&self.base_url, path, &body).await
    }

    pub(crate) async fn post_nested<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        path: &str,
        body: B,
    ) -> Result<T, AppError> {
        let client = self.client.with_timeout(NESTED_READ_TIMEOUT);
        client.post_data(&self.base_url, path, &body).await
    }

    pub(crate) async fn post_bulk<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        path: &str,
        body: B,
    ) -> Result<T, AppError> {
        let client = self.client.with_timeout(BULK_TIMEOUT);
        client.post_data(&self.base_url, path, &body).await
    }

    pub(crate) async fn by_ids<T: DeserializeOwned>(
        &self,
        path: &str,
        ids: &[Uuid],
    ) -> Result<Vec<T>, AppError> {
        fetch_in_batches(ids, MAX_BATCH_IDS, |ids| self.post(path, Ids { ids })).await
    }

    pub(crate) async fn by_ids_nested<T: DeserializeOwned>(
        &self,
        path: &str,
        ids: &[Uuid],
    ) -> Result<Vec<T>, AppError> {
        fetch_in_batches(ids, MAX_BATCH_IDS, |ids| {
            self.post_nested(path, Ids { ids })
        })
        .await
    }

    pub(crate) async fn count_by_ids(&self, path: &str, ids: &[Uuid]) -> Result<i64, AppError> {
        let counts: Vec<i64> = fetch_in_batches(ids, MAX_BATCH_IDS, |ids| async {
            let found: Count = self.post(path, Ids { ids }).await?;
            Ok(vec![found.count])
        })
        .await?;
        Ok(counts.into_iter().sum())
    }

    pub(crate) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let client = self.client.with_timeout(NESTED_READ_TIMEOUT);
        client.request(method, &self.base_url, path)
    }

    pub(crate) fn request_as(&self, bearer: &str, method: Method, path: &str) -> RequestBuilder {
        let client = self.client.with_timeout(BULK_TIMEOUT);
        client.request_as(bearer, method, &self.base_url, path)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Codes {
    pub(crate) unavailable: &'static str,
    pub(crate) refused: &'static str,
}

impl Codes {
    pub(crate) async fn send(
        self,
        request: RequestBuilder,
        path: &str,
    ) -> Result<Response, AppError> {
        request.send().await.map_err(|err| {
            tracing::error!(path, error = %err.without_url(), "service write failed");
            AppError::service_unavailable(self.unavailable)
        })
    }

    pub(crate) async fn accept(
        self,
        response: Response,
        path: &str,
        forwarded: &[StatusCode],
    ) -> Result<Response, AppError> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        if !forwarded.contains(&status) {
            tracing::error!(path, status = status.as_u16(), "service refused a write");
            return Err(AppError::service_unavailable(self.unavailable));
        }
        let refusal = read_refusal(response).await;
        let refusal = refusal.unwrap_or_else(|| Refusal::new(self.refused));
        Err(match status {
            StatusCode::BAD_REQUEST => AppError::BadRequest(refusal),
            StatusCode::FORBIDDEN => AppError::Forbidden(refusal),
            StatusCode::NOT_FOUND => AppError::NotFound(refusal),
            _ => AppError::Conflict(refusal),
        })
    }

    pub(crate) async fn read<T: DeserializeOwned>(
        self,
        response: Response,
        path: &str,
    ) -> Result<T, AppError> {
        let envelope: Envelope<T> = response.json().await.map_err(|err| {
            tracing::error!(path, error = %err.without_url(), "service answered unreadable data");
            AppError::service_unavailable(self.unavailable)
        })?;
        Ok(envelope.data)
    }
}

pub(crate) fn with_query(path: &str, params: &[(&str, Option<String>)]) -> String {
    let mut full = path.to_owned();
    for (name, value) in params {
        if let Some(value) = value {
            full.push(if full.contains('?') { '&' } else { '?' });
            full.push_str(name);
            full.push('=');
            full.push_str(&uri_encode(value));
        }
    }
    full
}
