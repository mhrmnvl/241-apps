use std::collections::{HashMap, HashSet};
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::normalize_required_url;
use crate::platform::ttl_cache::TtlCache;

const BATCH_LIMIT: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub identifier: String,
    pub name: String,
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError>;
}

pub struct HttpProfileLookup {
    client: ServiceClient,
    base_url: String,
    cache: TtlCache<Uuid, Option<ProfileSummary>>,
}

impl HttpProfileLookup {
    pub fn new(client: ServiceClient, base_url: String, ttl: Duration, max_entries: usize) -> Self {
        Self {
            client,
            base_url: normalize_required_url(base_url),
            cache: TtlCache::new(ttl, max_entries),
        }
    }

    async fn store_chunk(
        &self,
        chunk: &[Uuid],
        rows: Vec<ProfileSummary>,
        resolved: &mut HashMap<Uuid, ProfileSummary>,
    ) {
        let mut by_id: HashMap<Uuid, ProfileSummary> =
            rows.into_iter().map(|row| (row.user_id, row)).collect();
        let mut to_cache = Vec::with_capacity(chunk.len());
        for &id in chunk {
            let found = by_id.remove(&id);
            if let Some(ref profile) = found {
                resolved.insert(id, profile.clone());
            }
            to_cache.push((id, found));
        }
        self.cache.insert_many(to_cache).await;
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

        let (cached, missing) = self.cache.get_many(&unique).await;
        let mut resolved: HashMap<Uuid, ProfileSummary> = cached
            .into_iter()
            .filter_map(|(id, maybe)| maybe.map(|profile| (id, profile)))
            .collect();

        for chunk in missing.chunks(BATCH_LIMIT) {
            let rows: Vec<ProfileSummary> = self
                .client
                .post_data(
                    &self.base_url,
                    "/profiles/batch",
                    &BatchProfilesRequest { user_ids: chunk },
                )
                .await?;
            self.store_chunk(chunk, rows, &mut resolved).await;
        }

        Ok(resolved)
    }
}
