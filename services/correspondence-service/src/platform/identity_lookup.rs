use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::profiles::{HasUserId, ProfileBatchClient, ProfileView};
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::{LookupOutcome, normalize_optional_url};
use platform_core::cache::TtlCache;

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

impl HasUserId for PersonProfileRef {
    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpIdentityLookup {
    client: ServiceClient,
    base_url: Option<String>,
    school_profile_cache: TtlCache<&'static str, Option<SchoolProfileRef>>,
    profiles: ProfileBatchClient<PersonProfileRef>,
}

impl HttpIdentityLookup {
    pub fn new(client: ServiceClient, base_url: String, ttl: Duration) -> Self {
        let base_url = normalize_optional_url(Some(base_url));
        Self {
            profiles: ProfileBatchClient::new(
                client.clone(),
                base_url.clone().unwrap_or_default(),
                ProfileView::Full,
                ttl,
                PROFILE_CACHE_MAX_ENTRIES,
            ),
            client,
            base_url,
            school_profile_cache: TtlCache::new(ttl, SCHOOL_PROFILE_MAX_ENTRIES),
        }
    }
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
        let cached = self.profiles.cached_by_user_ids(user_ids).await;
        if user_ids.iter().all(|id| cached.contains_key(id)) {
            return LookupOutcome::ok(cached);
        }
        if self.base_url.is_none() {
            tracing::warn!("IDENTITY_SERVICE_URL is empty; degrading profiles batch lookup");
            return LookupOutcome::degraded(cached);
        }
        let (found, failure) = self.profiles.find_available(user_ids).await;
        let Some(failure) = failure else {
            return LookupOutcome::ok(found);
        };
        tracing::warn!(
            error = %failure.error,
            chunk_len = failure.chunk_len,
            "identity profiles batch lookup failed; degrading"
        );
        LookupOutcome::degraded(found)
    }
}
