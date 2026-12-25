use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::post_ids_chunked;
use platform_core::cache::TtlCache;

pub const EMPLOYEE_CACHE_TTL: Duration = Duration::from_secs(600);
pub const EMPLOYEE_CACHE_MAX_ENTRIES: usize = 5_000;
pub const EMPLOYEE_BATCH_CHUNK_SIZE: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
}

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError>;
    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError>;
    async fn employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError>;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EmployeeByUserWire {
    employee_id: Option<Uuid>,
}

#[derive(Deserialize)]
struct EmployeeExistsWire {
    exists: bool,
}

pub struct HttpEmployeeLookup {
    client: ServiceClient,
    base_url: String,
    cache: TtlCache<Uuid, Option<Uuid>>,
}

impl HttpEmployeeLookup {
    pub fn new(client: ServiceClient, base_url: String) -> Self {
        Self::with_cache(
            client,
            base_url,
            EMPLOYEE_CACHE_TTL,
            EMPLOYEE_CACHE_MAX_ENTRIES,
        )
    }

    pub fn with_cache(
        client: ServiceClient,
        base_url: String,
        ttl: Duration,
        max_entries: usize,
    ) -> Self {
        Self {
            client,
            base_url,
            cache: TtlCache::new(ttl, max_entries),
        }
    }
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn find_employee_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        if let Some(cached) = self.cache.get(&user_id).await {
            return Ok(cached);
        }
        let resp: Option<EmployeeByUserWire> = self
            .client
            .get_data(&self.base_url, &format!("/employees/by-user/{user_id}"))
            .await?;
        let employee_id = resp.and_then(|row| row.employee_id);
        self.cache.insert(user_id, employee_id).await;
        Ok(employee_id)
    }

    async fn employee_exists(&self, id: Uuid) -> Result<bool, AppError> {
        let resp: EmployeeExistsWire = self
            .client
            .get_data(&self.base_url, &format!("/employees/{id}/exists"))
            .await?;
        Ok(resp.exists)
    }

    async fn employees_by_ids(&self, ids: &[Uuid]) -> Result<Vec<EmployeeRef>, AppError> {
        post_ids_chunked(
            &self.client,
            &self.base_url,
            "/employees/by-ids",
            ids,
            EMPLOYEE_BATCH_CHUNK_SIZE,
        )
        .await
    }
}
