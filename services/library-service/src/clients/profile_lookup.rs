use std::collections::HashMap;

use async_trait::async_trait;
use platform_core::error::AppError;
use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use serde::Deserialize;
use uuid::Uuid;

#[async_trait]
pub trait ProfileLookupPort: Send + Sync {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError>;
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileRow {
    user_id: Uuid,
    name: String,
}

impl Profile for ProfileRow {
    const VIEW: ProfileView = ProfileView::Names;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

pub type HttpProfileLookup = ProfileBatchClient<ProfileRow>;

#[async_trait]
impl ProfileLookupPort for HttpProfileLookup {
    async fn resolve_names(&self, user_ids: &[Uuid]) -> Result<HashMap<Uuid, String>, AppError> {
        let rows = Self::find_by_user_ids(self, user_ids).await?;
        Ok(rows.into_iter().map(|(id, row)| (id, row.name)).collect())
    }
}
