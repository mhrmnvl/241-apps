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
    #[serde(default)]
    pub avatar_storage_key: Option<String>,
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError>;
}

struct CachedProfile {
    profile: Option<ProfileSummary>,
    expires_at: Instant,
    seq: u64,
}

#[derive(Default)]
struct CacheInner {
    entries: HashMap<Uuid, CachedProfile>,
    next_seq: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchProfilesRequest<'a> {
    user_ids: &'a [Uuid],
}

pub struct HttpProfileLookup {
    client: ServiceClient,
    base_url: String,
    ttl: Duration,
    max_entries: usize,
    cache: Mutex<CacheInner>,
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
            cache: Mutex::new(CacheInner::default()),
        }
    }

    fn cache_enabled(&self) -> bool {
        !self.ttl.is_zero() && self.max_entries > 0
    }

    async fn read_cached(&self, unique: &[Uuid]) -> (HashMap<Uuid, ProfileSummary>, Vec<Uuid>) {
        if !self.cache_enabled() {
            return (HashMap::with_capacity(unique.len()), unique.to_vec());
        }
        let mut resolved = HashMap::with_capacity(unique.len());
        let mut missing = Vec::new();
        let now = Instant::now();
        let mut guard = self.cache.lock().await;
        guard.entries.retain(|_, entry| entry.expires_at > now);
        for &id in unique {
            if let Some(entry) = guard.entries.get(&id) {
                if let Some(profile) = &entry.profile {
                    resolved.insert(id, profile.clone());
                }
            } else {
                missing.push(id);
            }
        }
        (resolved, missing)
    }

    fn insert_cached(
        &self,
        cache: &mut CacheInner,
        user_id: Uuid,
        profile: Option<ProfileSummary>,
        now: Instant,
    ) {
        if !self.cache_enabled() {
            return;
        }
        cache.entries.retain(|_, entry| entry.expires_at > now);
        while !cache.entries.contains_key(&user_id) && cache.entries.len() >= self.max_entries {
            let Some(oldest) = cache
                .entries
                .iter()
                .min_by_key(|(_, entry)| (entry.expires_at, entry.seq))
                .map(|(k, _)| *k)
            else {
                break;
            };
            cache.entries.remove(&oldest);
        }
        cache.next_seq = cache.next_seq.saturating_add(1);
        let seq = cache.next_seq;
        cache.entries.insert(
            user_id,
            CachedProfile {
                profile,
                expires_at: now + self.ttl,
                seq,
            },
        );
    }

    async fn fetch_and_cache_chunk(
        &self,
        chunk: &[Uuid],
        resolved: &mut HashMap<Uuid, ProfileSummary>,
    ) -> Result<(), AppError> {
        let rows: Vec<ProfileSummary> = self
            .client
            .post_data(
                &self.base_url,
                "/profiles/batch",
                &BatchProfilesRequest { user_ids: chunk },
            )
            .await?;
        let mut by_id: HashMap<Uuid, ProfileSummary> =
            rows.into_iter().map(|row| (row.user_id, row)).collect();
        let now = Instant::now();
        let mut guard = self.cache.lock().await;
        for &id in chunk {
            let profile = by_id.remove(&id);
            self.insert_cached(&mut guard, id, profile.clone(), now);
            if let Some(found) = profile {
                resolved.insert(id, found);
            }
        }
        Ok(())
    }
}

fn deduplicate_ids(user_ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(user_ids.len());
    user_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect()
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        let unique = deduplicate_ids(user_ids);
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let (mut resolved, missing) = self.read_cached(&unique).await;
        for chunk in missing.chunks(BATCH_LIMIT) {
            self.fetch_and_cache_chunk(chunk, &mut resolved).await?;
        }
        Ok(resolved)
    }
}
