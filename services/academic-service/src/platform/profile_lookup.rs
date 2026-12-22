use platform_core::ids::dedup_uuids;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use uuid::Uuid;

const BATCH_LIMIT: usize = 200;
const DEFAULT_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub name: String,
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError>;
}

struct CachedProfile {
    profile: Option<ProfileSummary>,
    expires_at: Instant,
}

pub struct HttpProfileLookup {
    client: ServiceClient,
    base_url: String,
    ttl: Duration,
    max_entries: usize,
    cache: Mutex<HashMap<Uuid, CachedProfile>>,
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

    fn caching_enabled(&self) -> bool {
        !self.ttl.is_zero() && self.max_entries > 0
    }

    fn insert_cached(
        &self,
        cache: &mut HashMap<Uuid, CachedProfile>,
        user_id: Uuid,
        profile: Option<ProfileSummary>,
        now: Instant,
    ) {
        if !self.caching_enabled() {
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
            CachedProfile {
                profile,
                expires_at: now + self.ttl,
            },
        );
    }

    async fn read_cached(&self, unique: &[Uuid]) -> (HashMap<Uuid, ProfileSummary>, Vec<Uuid>) {
        if !self.caching_enabled() {
            return (HashMap::with_capacity(unique.len()), unique.to_vec());
        }
        let mut result = HashMap::with_capacity(unique.len());
        let mut missing = Vec::new();
        let now = Instant::now();
        let mut guard = self.cache.lock().await;
        guard.retain(|_, entry| entry.expires_at > now);
        for &id in unique {
            if let Some(entry) = guard.get(&id) {
                if let Some(profile) = &entry.profile {
                    result.insert(id, profile.clone());
                }
            } else {
                missing.push(id);
            }
        }
        (result, missing)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchRequest<'a> {
    user_ids: &'a [Uuid],
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        let unique = dedup_uuids(user_ids.iter().copied());
        if unique.is_empty() {
            return Ok(HashMap::new());
        }

        let (mut result, missing) = self.read_cached(&unique).await;

        for chunk in missing.chunks(BATCH_LIMIT) {
            let rows: Vec<ProfileSummary> = self
                .client
                .post_data(
                    &self.base_url,
                    "/profiles/batch",
                    &BatchRequest { user_ids: chunk },
                )
                .await?;
            let fetched: HashMap<Uuid, ProfileSummary> =
                rows.into_iter().map(|row| (row.user_id, row)).collect();
            if self.caching_enabled() {
                let now = Instant::now();
                let mut guard = self.cache.lock().await;
                for &id in chunk {
                    self.insert_cached(&mut guard, id, fetched.get(&id).cloned(), now);
                }
            }
            result.extend(fetched);
        }

        Ok(result)
    }
}
