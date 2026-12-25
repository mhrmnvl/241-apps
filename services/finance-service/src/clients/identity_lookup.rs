use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use service_clients::identity::IdentityClient;
pub use service_clients::identity::SchoolProfileRef;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonProfileRef {
    pub user_id: Uuid,
    pub name: String,
}

#[async_trait]
pub trait IdentityLookupPort: Send + Sync {
    async fn get_school_profile(&self) -> Result<SchoolProfileRef, AppError>;
    async fn find_by_user_ids(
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
    async fn get_school_profile(&self) -> Result<SchoolProfileRef, AppError> {
        Ok(self.identity.required_school_profile().await?.into())
    }

    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        self.profiles.find_by_user_ids(user_ids).await
    }
}
