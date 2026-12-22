use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::profiles::{HasUserId, ProfileBatchClient, ProfileView};
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const DEFAULT_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub username: String,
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

impl HasUserId for ProfileSummary {
    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpProfileLookup {
    profiles: ProfileBatchClient<ProfileSummary>,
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
            profiles: ProfileBatchClient::new(
                client,
                base_url,
                ProfileView::Full,
                ttl,
                max_entries,
            ),
        }
    }
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        self.profiles.find_by_user_ids(user_ids).await
    }
}
