use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::profiles::{HasUserId, ProfileBatchClient, ProfileView};
use platform_core::service_client::ServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const DEFAULT_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub user_id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    #[serde(deserialize_with = "crate::platform::deserialize_flexible_date")]
    pub birth_date: Date,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
}

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError>;
    async fn invalidate(&self, user_id: Uuid);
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

    async fn invalidate(&self, user_id: Uuid) {
        self.profiles.invalidate(user_id).await;
    }
}
