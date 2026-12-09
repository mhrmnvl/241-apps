use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::ttl_cache::TtlCache;
use crate::platform::{LookupOutcome, normalize_optional_url};

const BATCH_LIMIT: usize = 200;
const SCHOOL_PROFILE_CACHE_KEY: &str = "default";
const SCHOOL_PROFILE_MAX_ENTRIES: usize = 16;
const PROFILE_CACHE_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonProfileRef {
    pub user_id: Uuid,
    pub name: String,
    #[serde(default)]
    pub gender: Option<String>,
    #[serde(default)]
    pub birth_place: Option<String>,
    #[serde(default)]
    pub birth_date: Option<String>,
}

#[async_trait]
pub trait IdentityLookupPort: Send + Sync {
    async fn get_school_profile(&self) -> LookupOutcome<Option<SchoolProfileRef>>;
    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> LookupOutcome<HashMap<Uuid, PersonProfileRef>>;
}

pub struct HttpIdentityLookup {
    client: ServiceClient,
    base_url: Option<String>,
    school_profile_cache: TtlCache<&'static str, Option<SchoolProfileRef>>,
    profile_cache: TtlCache<Uuid, Option<PersonProfileRef>>,
}

impl HttpIdentityLookup {
    pub fn new(client: ServiceClient, base_url: String, ttl: Duration) -> Self {
        Self {
            client,
            base_url: normalize_optional_url(Some(base_url)),
            school_profile_cache: TtlCache::new(ttl, SCHOOL_PROFILE_MAX_ENTRIES),
            profile_cache: TtlCache::new(ttl, PROFILE_CACHE_MAX_ENTRIES),
        }
    }

    async fn store_profile_chunk(
        &self,
        chunk: &[Uuid],
        rows: Vec<PersonProfileRef>,
        resolved: &mut HashMap<Uuid, PersonProfileRef>,
    ) {
        let mut by_id: HashMap<Uuid, PersonProfileRef> =
            rows.into_iter().map(|row| (row.user_id, row)).collect();
        let mut to_cache = Vec::with_capacity(chunk.len());
        for &id in chunk {
            let profile = by_id.remove(&id);
            if let Some(ref found) = profile {
                resolved.insert(id, found.clone());
            }
            to_cache.push((id, profile));
        }
        self.profile_cache.insert_many(to_cache).await;
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchProfilesRequest<'a> {
    user_ids: &'a [Uuid],
}

#[async_trait]
impl IdentityLookupPort for HttpIdentityLookup {
    async fn get_school_profile(&self) -> LookupOutcome<Option<SchoolProfileRef>> {
        if let Some(cached) = self
            .school_profile_cache
            .get(&SCHOOL_PROFILE_CACHE_KEY)
            .await
        {
            return LookupOutcome::ok(cached);
        }
        let Some(base_url) = self.base_url.as_deref() else {
            tracing::warn!("IDENTITY_SERVICE_URL is empty; degrading school profile lookup");
            return LookupOutcome::degraded(None);
        };
        match self
            .client
            .get_data::<Option<SchoolProfileRef>>(base_url, "/school-units/profile")
            .await
        {
            Ok(profile) => {
                self.school_profile_cache
                    .insert(SCHOOL_PROFILE_CACHE_KEY, profile.clone())
                    .await;
                LookupOutcome::ok(profile)
            }
            Err(err) => {
                tracing::warn!(error = %err, "identity school profile lookup failed; degrading");
                LookupOutcome::degraded(None)
            }
        }
    }

    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> LookupOutcome<HashMap<Uuid, PersonProfileRef>> {
        if user_ids.is_empty() {
            return LookupOutcome::ok(HashMap::new());
        }
        let (cached, missing) = self.profile_cache.get_many(user_ids).await;
        let mut resolved: HashMap<Uuid, PersonProfileRef> = cached
            .into_iter()
            .filter_map(|(id, maybe)| maybe.map(|profile| (id, profile)))
            .collect();
        if missing.is_empty() {
            return LookupOutcome::ok(resolved);
        }
        let Some(base_url) = self.base_url.as_deref() else {
            tracing::warn!("IDENTITY_SERVICE_URL is empty; degrading profiles batch lookup");
            return LookupOutcome::degraded(resolved);
        };
        for chunk in missing.chunks(BATCH_LIMIT) {
            let body = BatchProfilesRequest { user_ids: chunk };
            match self
                .client
                .post_data::<BatchProfilesRequest<'_>, Vec<PersonProfileRef>>(
                    base_url,
                    "/profiles/batch",
                    &body,
                )
                .await
            {
                Ok(rows) => self.store_profile_chunk(chunk, rows, &mut resolved).await,
                Err(err) => {
                    tracing::warn!(
                        error = %err,
                        chunk_len = chunk.len(),
                        "identity profiles batch lookup failed; degrading"
                    );
                    return LookupOutcome::degraded(resolved);
                }
            }
        }
        LookupOutcome::ok(resolved)
    }
}
