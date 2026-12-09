use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use utoipa::ToSchema;
use uuid::Uuid;

const BATCH_LIMIT: usize = 200;
const DEFAULT_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SchoolProfileRef {
    pub name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub nsm: Option<String>,
    #[serde(default)]
    pub npsn: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub surname: Option<String>,
    #[serde(default)]
    pub type_name: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError>;
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError>;
}

struct CachedName {
    name: String,
    expires_at: Instant,
}

pub struct HttpProfileLookup {
    client: ServiceClient,
    base_url: String,
    ttl: Duration,
    max_entries: usize,
    cache: Mutex<HashMap<Uuid, CachedName>>,
}

impl HttpProfileLookup {
    pub fn new(client: ServiceClient, base_url: String, ttl: Duration) -> Self {
        Self::with_max_entries(client, base_url, ttl, DEFAULT_MAX_ENTRIES)
    }

    pub fn with_max_entries(
        client: ServiceClient,
        base_url: String,
        ttl: Duration,
        max_entries: usize,
    ) -> Self {
        Self {
            client,
            base_url,
            ttl,
            max_entries,
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn insert_cached(
        &self,
        cache: &mut HashMap<Uuid, CachedName>,
        user_id: Uuid,
        name: String,
        now: Instant,
    ) {
        if self.ttl.is_zero() || self.max_entries == 0 {
            return;
        }
        cache.retain(|_, entry| entry.expires_at > now);
        while !cache.contains_key(&user_id) && cache.len() >= self.max_entries {
            let oldest = cache
                .iter()
                .min_by_key(|(_, entry)| entry.expires_at)
                .map(|(k, _)| *k);
            let Some(oldest) = oldest else {
                break;
            };
            cache.remove(&oldest);
        }
        cache.insert(
            user_id,
            CachedName {
                name,
                expires_at: now + self.ttl,
            },
        );
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchRequest<'a> {
    user_ids: &'a [Uuid],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileRow {
    user_id: Uuid,
    name: String,
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError> {
        let unique: Vec<Uuid> = user_ids
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        if unique.is_empty() {
            return Ok(HashMap::new());
        }

        let mut result = HashMap::with_capacity(unique.len());
        let mut missing = Vec::new();
        {
            let now = Instant::now();
            let mut guard = self.cache.lock().await;
            guard.retain(|_, entry| entry.expires_at > now);
            for id in unique {
                if let Some(entry) = guard.get(&id) {
                    result.insert(id, entry.name.clone());
                } else {
                    missing.push(id);
                }
            }
        }

        for chunk in missing.chunks(BATCH_LIMIT) {
            let rows: Vec<ProfileRow> = self
                .client
                .post_data(
                    &self.base_url,
                    "/profiles/batch",
                    &BatchRequest { user_ids: chunk },
                )
                .await?;
            let now = Instant::now();
            let mut guard = self.cache.lock().await;
            for row in rows {
                self.insert_cached(&mut guard, row.user_id, row.name.clone(), now);
                result.insert(row.user_id, row.name);
            }
        }

        Ok(result)
    }

    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/school-units/profile")
            .await
    }
}
