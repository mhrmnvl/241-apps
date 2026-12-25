use std::time::Duration;

use async_trait::async_trait;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::{LookupOutcome, normalize_optional_url};
use platform_core::cache::TtlCache;

const DIRECTORY_CACHE_KEY: &str = "default";
const MAX_CACHE_ENTRIES: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeDirectoryRow {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
    #[serde(default)]
    pub positions: Vec<String>,
}

#[async_trait]
pub trait EmployeeLookupPort: Send + Sync {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>>;
}

pub struct HttpEmployeeLookup {
    client: ServiceClient,
    base_url: Option<String>,
    cache: TtlCache<&'static str, Vec<EmployeeDirectoryRow>>,
}

impl HttpEmployeeLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>, ttl: Duration) -> Self {
        Self {
            client,
            base_url: normalize_optional_url(base_url),
            cache: TtlCache::new(ttl, MAX_CACHE_ENTRIES),
        }
    }
}

#[async_trait]
impl EmployeeLookupPort for HttpEmployeeLookup {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>> {
        if let Some(cached) = self.cache.get(&DIRECTORY_CACHE_KEY).await {
            return LookupOutcome::ok(cached);
        }
        let Some(base_url) = self.base_url.as_deref() else {
            tracing::warn!("EMPLOYEE_SERVICE_URL is not configured; degrading employees lookup");
            return LookupOutcome::degraded(Vec::new());
        };
        match self
            .client
            .get_data::<Vec<EmployeeDirectoryRow>>(base_url, "/employees/directory")
            .await
        {
            Ok(rows) => {
                self.cache.insert(DIRECTORY_CACHE_KEY, rows.clone()).await;
                LookupOutcome::ok(rows)
            }
            Err(err) => {
                tracing::warn!(error = %err, "employee directory lookup failed; degrading");
                LookupOutcome::degraded(Vec::new())
            }
        }
    }
}
