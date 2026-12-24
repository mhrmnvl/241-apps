use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use service_clients::identity::{IdentityClient, SchoolIdentitySnapshot};
use utoipa::ToSchema;
use uuid::Uuid;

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
}

#[async_trait]
pub trait IdentityLookupPort: Send + Sync {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError>;
    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError>;
}

impl Profile for PersonProfileRef {
    const VIEW: ProfileView = ProfileView::Names;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpIdentityLookup {
    identity: IdentityClient,
    profiles: ProfileBatchClient<PersonProfileRef>,
}

impl HttpIdentityLookup {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        let base_url = base_url.into();
        Self {
            profiles: ProfileBatchClient::new(client.clone(), base_url.clone(), Duration::ZERO),
            identity: IdentityClient::new(client, base_url),
        }
    }
}

#[async_trait]
impl IdentityLookupPort for HttpIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        let school = self.identity.school_profile().await?;
        Ok(school.map(SchoolProfileRef::from))
    }

    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        self.profiles.find_by_user_ids(user_ids).await
    }
}
