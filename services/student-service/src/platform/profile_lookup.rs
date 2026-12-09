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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub identifier: String,
    pub is_active: bool,
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub avatar_storage_key: Option<String>,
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

    fn cache_enabled(&self) -> bool {
        !self.ttl.is_zero() && self.max_entries > 0
    }

    async fn read_cache(
        &self,
        unique: &[Uuid],
        result: &mut HashMap<Uuid, ProfileSummary>,
    ) -> Vec<Uuid> {
        if !self.cache_enabled() {
            return unique.to_vec();
        }
        let now = Instant::now();
        let mut guard = self.cache.lock().await;
        guard.retain(|_, entry| entry.expires_at > now);
        let mut missing = Vec::new();
        for &id in unique {
            if let Some(entry) = guard.get(&id) {
                if let Some(ref profile) = entry.profile {
                    result.insert(id, profile.clone());
                }
            } else {
                missing.push(id);
            }
        }
        missing
    }

    fn insert_cached(
        &self,
        cache: &mut HashMap<Uuid, CachedProfile>,
        user_id: Uuid,
        profile: Option<ProfileSummary>,
        now: Instant,
    ) {
        if !self.cache_enabled() {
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

    async fn store_chunk(
        &self,
        chunk: &[Uuid],
        rows: Vec<ProfileSummary>,
        result: &mut HashMap<Uuid, ProfileSummary>,
    ) {
        let mut by_id: HashMap<Uuid, ProfileSummary> =
            rows.into_iter().map(|row| (row.user_id, row)).collect();
        if !self.cache_enabled() {
            for &id in chunk {
                if let Some(profile) = by_id.remove(&id) {
                    result.insert(id, profile);
                }
            }
            return;
        }
        let now = Instant::now();
        let mut guard = self.cache.lock().await;
        for &id in chunk {
            let found = by_id.remove(&id);
            self.insert_cached(&mut guard, id, found.clone(), now);
            if let Some(profile) = found {
                result.insert(id, profile);
            }
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchProfilesRequest<'a> {
    user_ids: &'a [Uuid],
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        let mut seen = HashSet::with_capacity(user_ids.len());
        let unique: Vec<Uuid> = user_ids
            .iter()
            .copied()
            .filter(|id| seen.insert(*id))
            .collect();
        if unique.is_empty() {
            return Ok(HashMap::new());
        }

        let mut result = HashMap::with_capacity(unique.len());
        let missing = self.read_cache(&unique, &mut result).await;

        for chunk in missing.chunks(BATCH_LIMIT) {
            let rows: Vec<ProfileSummary> = self
                .client
                .post_data(
                    &self.base_url,
                    "/profiles/batch",
                    &BatchProfilesRequest { user_ids: chunk },
                )
                .await?;
            self.store_chunk(chunk, rows, &mut result).await;
        }

        Ok(result)
    }
}
