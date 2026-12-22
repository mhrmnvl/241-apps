use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::profiles::{HasUserId, ProfileBatchClient, ProfileView};
use platform_core::service_client::ServiceClient;
use serde::Deserialize;
use uuid::Uuid;

const DEFAULT_MAX_ENTRIES: usize = 2_000;

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError>;
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileRow {
    user_id: Uuid,
    name: String,
}

impl HasUserId for ProfileRow {
    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub struct HttpProfileLookup {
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
            profiles: ProfileBatchClient::new(
                client,
                base_url,
                ProfileView::Names,
                ttl,
                max_entries,
            ),
        }
    }
}

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError> {
        let rows = self.profiles.find_by_user_ids(user_ids).await?;
        Ok(rows.into_iter().map(|(id, row)| (id, row.name)).collect())
    }
}
