use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use service_clients::identity::{IdentityClient, SchoolIdentitySnapshot};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::platform::{LookupOutcome, answer_or_default, normalize_optional_url};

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

impl From<SchoolIdentitySnapshot> for SchoolProfileRef {
    fn from(school: SchoolIdentitySnapshot) -> Self {
        Self {
            name: school.name,
            email: school.email,
            phone: school.phone,
            nsm: school.nsm,
            npsn: school.npsn,
            address: school.address,
        }
    }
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

    async fn required_school_profile(&self) -> Result<SchoolProfileRef, AppError> {
        let found = self.get_school_profile().await;
        if found.degraded {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        found
            .data
            .ok_or_else(|| AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))
    }

    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> LookupOutcome<HashMap<Uuid, PersonProfileRef>>;
}

impl Profile for PersonProfileRef {
    const VIEW: ProfileView = ProfileView::Full;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpIdentityLookup {
    identity: Option<IdentityClient>,
    school_profile: TtlCache<(), Option<SchoolIdentitySnapshot>>,
    profiles: ProfileBatchClient<PersonProfileRef>,
}

impl HttpIdentityLookup {
    pub fn new(client: ServiceClient, base_url: String, ttl: Duration) -> Self {
        let base_url = normalize_optional_url(Some(base_url));
        Self {
            profiles: ProfileBatchClient::with_max_entries(
                client.clone(),
                base_url.clone().unwrap_or_default(),
                ttl,
                PROFILE_CACHE_MAX_ENTRIES,
            ),
            identity: base_url.map(|url| IdentityClient::new(client, url)),
            school_profile: TtlCache::new(ttl, 1),
        }
    }
}

#[async_trait]
impl IdentityLookupPort for HttpIdentityLookup {
    async fn get_school_profile(&self) -> LookupOutcome<Option<SchoolProfileRef>> {
        let answer = self.identity.as_ref().map(|identity| {
            self.school_profile
                .get_or_fetch((), identity.school_profile())
        });
        let found = answer_or_default("identity", answer).await;
        LookupOutcome {
            data: found.data.map(SchoolProfileRef::from),
            degraded: found.degraded,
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
        if self.identity.is_none() {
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
