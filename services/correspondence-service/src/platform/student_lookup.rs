use std::time::Duration;

use async_trait::async_trait;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::ttl_cache::TtlCache;
use crate::platform::{LookupOutcome, normalize_optional_url};

const DIRECTORY_CACHE_KEY: &str = "default";
const MAX_CACHE_ENTRIES: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentDirectoryRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub nisn: String,
    #[serde(default)]
    pub active_classroom_id: Option<Uuid>,
}

#[async_trait]
pub trait StudentLookupPort: Send + Sync {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentDirectoryRow>>;
}

pub struct HttpStudentLookup {
    client: ServiceClient,
    base_url: Option<String>,
    cache: TtlCache<&'static str, Vec<StudentDirectoryRow>>,
}

impl HttpStudentLookup {
    pub fn new(client: ServiceClient, base_url: Option<String>, ttl: Duration) -> Self {
        Self {
            client,
            base_url: normalize_optional_url(base_url),
            cache: TtlCache::new(ttl, MAX_CACHE_ENTRIES),
        }
    }
}

#[async_trait]
impl StudentLookupPort for HttpStudentLookup {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentDirectoryRow>> {
        if let Some(cached) = self.cache.get(&DIRECTORY_CACHE_KEY).await {
            return LookupOutcome::ok(cached);
        }
        let Some(base_url) = self.base_url.as_deref() else {
            tracing::warn!("STUDENT_SERVICE_URL is not configured; degrading students lookup");
            return LookupOutcome::degraded(Vec::new());
        };
        match self
            .client
            .get_data::<Vec<StudentDirectoryRow>>(base_url, "/students/directory?status=ACTIVE")
            .await
        {
            Ok(rows) => {
                self.cache.insert(DIRECTORY_CACHE_KEY, rows.clone()).await;
                LookupOutcome::ok(rows)
            }
            Err(err) => {
                tracing::warn!(error = %err, "student active directory lookup failed; degrading");
                LookupOutcome::degraded(Vec::new())
            }
        }
    }
}
