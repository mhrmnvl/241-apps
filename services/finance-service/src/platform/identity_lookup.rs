use platform_core::profiles::{HasUserId, ProfileBatchClient, ProfileView};
use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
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

impl HasUserId for PersonProfileRef {
    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpIdentityLookup {
    client: ServiceClient,
    base_url: String,
    profiles: ProfileBatchClient<PersonProfileRef>,
}

impl HttpIdentityLookup {
    pub fn new(client: ServiceClient, base_url: impl Into<String>) -> Self {
        let base_url = base_url.into();
        Self {
            profiles: ProfileBatchClient::new(
                client.clone(),
                base_url.clone(),
                ProfileView::Names,
                Duration::ZERO,
                0,
            ),
            client,
            base_url,
        }
    }
}

#[async_trait]
impl IdentityLookupPort for HttpIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        self.client
            .get_data(&self.base_url, "/school-units/profile")
            .await
    }

    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        self.profiles.find_by_user_ids(user_ids).await
    }
}
