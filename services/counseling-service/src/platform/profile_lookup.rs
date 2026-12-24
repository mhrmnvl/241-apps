use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use service_clients::identity::{IdentityClient, SchoolIdentitySnapshot};
use utoipa::ToSchema;
use uuid::Uuid;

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

impl From<SchoolIdentitySnapshot> for SchoolProfileRef {
    fn from(school: SchoolIdentitySnapshot) -> Self {
        Self {
            name: school.name,
            email: school.email,
            phone: school.phone,
            nsm: school.nsm,
            npsn: school.npsn,
            address: school.address,
            surname: school.surname,
            type_name: school.type_name,
            website: school.website,
        }
    }
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError>;
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError>;
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileRow {
    user_id: Uuid,
    name: String,
}

impl Profile for ProfileRow {
    const VIEW: ProfileView = ProfileView::Names;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpProfileLookup {
    identity: IdentityClient,
    profiles: ProfileBatchClient<ProfileRow>,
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
            profiles: ProfileBatchClient::with_max_entries(
                client.clone(),
                base_url.clone(),
                ttl,
                max_entries,
            ),
            identity: IdentityClient::new(client, base_url),
        }
    }
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError> {
        let rows = self.profiles.find_by_user_ids(user_ids).await?;
        Ok(rows.into_iter().map(|(id, row)| (id, row.name)).collect())
    }

    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        let school = self.identity.school_profile().await?;
        Ok(school.map(SchoolProfileRef::from))
    }
}
